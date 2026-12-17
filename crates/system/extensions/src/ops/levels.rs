use crate::inbox::{Message, Outbox};
use libpulse_binding::{
    def::BufferAttr,
    sample::{Format, Spec},
    stream::Direction,
};
use libpulse_simple_binding::Simple;
use rustfft::{FftPlanner, num_complex::Complex32};
use serde_json::json;
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

const SIZE: usize = 2048;
const STEP: usize = SIZE / 2;
const RATE: u32 = 48000;

#[derive(Default)]
pub struct Levels(HashMap<u64, Arc<AtomicBool>>);
impl Levels {
    pub fn start(&mut self, id: u64, source: String, bands: usize, outbox: Outbox) {
        let running = Arc::new(AtomicBool::new(true));
        self.0.insert(id, running.clone());
        thread::spawn(move || {
            if let Err(e) = listen(&source, bands.clamp(1, 64), &running, |reading| {
                outbox.send(Message::Event(id, reading))
            }) {
                eprintln!("roof-extensions: output levels: {e}");
            }
        });
    }
    pub fn stop(&mut self, id: u64) {
        if let Some(running) = self.0.remove(&id) {
            running.store(false, Ordering::Relaxed);
        }
    }
}
fn listen(
    source: &str,
    bands: usize,
    running: &AtomicBool,
    publish: impl Fn(String),
) -> Result<(), crate::Error> {
    let spec = Spec {
        format: Format::FLOAT32NE,
        channels: 1,
        rate: RATE,
    };
    let attr = BufferAttr {
        maxlength: u32::MAX,
        tlength: u32::MAX,
        prebuf: u32::MAX,
        minreq: u32::MAX,
        fragsize: STEP as u32 * 4,
    };
    let monitor = Simple::new(
        None,
        "Roof",
        Direction::Record,
        Some(source),
        "Visualizer",
        &spec,
        None,
        Some(&attr),
    )?;
    let fft = FftPlanner::<f32>::new().plan_fft_forward(SIZE);
    let mut scratch = vec![Complex32::default(); fft.get_inplace_scratch_len()];
    let mut block = [Complex32::default(); SIZE];
    let mut samples = [0f32; SIZE];
    let window: Vec<_> = (0..SIZE)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / SIZE as f32).cos())
        .collect();
    let indices: Vec<_> = (1..=STEP)
        .map(|i| {
            let hz = (i as f32 * RATE as f32) / SIZE as f32;
            ((hz / 40.).ln() / 500f32.ln() * bands as f32) as usize
        })
        .collect();
    let mut bytes = [0u8; STEP * 4];
    let mut levels = vec![0f32; bands];
    while running.load(Ordering::Relaxed) {
        monitor.read(&mut bytes)?;
        samples.copy_within(STEP.., 0);
        let mut power = 0.;
        for (dest, src) in samples[STEP..].iter_mut().zip(bytes.as_chunks::<4>().0) {
            *dest = f32::from_ne_bytes(*src);
            power += *dest * *dest;
        }
        for ((target, sample), gain) in block.iter_mut().zip(samples).zip(&window) {
            target.re = sample * gain;
            target.im = 0.;
        }
        fft.process_with_scratch(&mut block, &mut scratch);
        levels.fill(0.);
        for (&index, value) in indices.iter().zip(&block[1..]) {
            if let Some(band) = levels.get_mut(index) {
                *band += value.norm_sqr();
            }
        }
        for band in &mut levels {
            *band = (band.sqrt() * 4. / SIZE as f32).min(1.);
        }
        publish(json!({"bands":levels,"level":(power/STEP as f32).sqrt().min(1.)}).to_string());
    }
    Ok(())
}
