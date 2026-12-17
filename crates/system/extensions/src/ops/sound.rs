use crate::decoder::decode;
use std::collections::HashMap;
use std::io::{self, Read};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use libpulse_binding::{
    def::BufferAttr,
    sample::{Format, Spec},
    stream::Direction,
};
use libpulse_simple_binding::Simple;
use serde::Deserialize;

use crate::inbox::{Message, Outbox};

const FRAME_BYTES: usize = 4;
const RATE: u32 = 48000;
const BLOCK: usize = 960 * FRAME_BYTES;
const MAX_CLIP: usize = RATE as usize * FRAME_BYTES;

pub type Samples = HashMap<String, Vec<Vec<u8>>>;
pub type Files = HashMap<String, Vec<String>>;

fn clip(path: &str) -> io::Result<Vec<u8>> {
    let mut child = decode(path)?;
    let mut bytes = Vec::new();
    let result = child
        .stdout
        .take()
        .expect("piped")
        .take(MAX_CLIP as u64 + 1)
        .read_to_end(&mut bytes);
    if result.is_err() || bytes.len() > MAX_CLIP {
        let _ = child.kill();
    }
    let ok = child.wait()?.success();
    result?;
    if !ok || bytes.is_empty() || bytes.len() > MAX_CLIP || !bytes.len().is_multiple_of(FRAME_BYTES)
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

pub fn samples(files: Files) -> Result<Samples, String> {
    let mut cache = HashMap::new();
    let mut bank = Samples::new();
    for (kind, paths) in files {
        let set = bank.entry(kind).or_default();
        for path in paths.into_iter().take(8) {
            if !cache.contains_key(&path) {
                cache.insert(path.clone(), clip(&path).map_err(|_| path.clone())?);
            }
            set.push(cache[&path].clone());
        }
    }
    Ok(bank)
}

#[derive(Deserialize)]
pub struct Play {
    path: String,
    name: String,
    repeat: bool,
    level: f32,
    fade: u32,
}

#[derive(Deserialize)]
pub struct Volume {
    level: f32,
    fade: u32,
    stop: bool,
}

struct Gain {
    value: f32,
    target: f32,
    left: u64,
    stopping: bool,
}

impl Gain {
    fn transition(&mut self, change: Volume) {
        if self.stopping && !change.stop {
            return;
        }
        self.target = change.level.clamp(0., 1.);
        self.left = u64::from(change.fade) * u64::from(RATE) / 1000;
        self.stopping = change.stop;
    }
    fn apply(&mut self, bytes: &mut [u8]) {
        for frame in bytes.as_chunks_mut::<FRAME_BYTES>().0 {
            if self.left == 0 {
                self.value = self.target
            } else {
                self.value += (self.target - self.value) / self.left as f32;
                self.left -= 1;
            }
            for part in frame.as_chunks_mut::<2>().0 {
                let sample = i16::from_le_bytes([part[0], part[1]]);
                part.copy_from_slice(&((f32::from(sample) * self.value) as i16).to_le_bytes());
            }
        }
    }
}

fn play(options: Play, changes: Receiver<Volume>) -> Result<(), crate::Error> {
    let spec = Spec {
        format: Format::S16le,
        rate: RATE,
        channels: 2,
    };
    let attr = BufferAttr {
        maxlength: u32::MAX,
        tlength: BLOCK as u32 * 4,
        prebuf: u32::MAX,
        minreq: BLOCK as u32,
        fragsize: u32::MAX,
    };
    let sink = Simple::new(
        None,
        "Roof",
        Direction::Playback,
        None,
        &options.name,
        &spec,
        None,
        Some(&attr),
    )?;
    let mut gain = Gain {
        value: 0.,
        target: options.level,
        left: u64::from(options.fade) * 48,
        stopping: false,
    };
    let mut bytes = [0u8; BLOCK];
    loop {
        let mut child = decode(&options.path)?;
        let mut input = child.stdout.take().expect("piped");
        let streamed = (|| -> Result<bool, crate::Error> {
            let mut sent = false;
            loop {
                for change in changes.try_iter() {
                    gain.transition(change);
                }
                if gain.stopping && gain.left == 0 {
                    return Ok(false);
                }
                let mut filled = 0;
                while filled < BLOCK {
                    let n = input.read(&mut bytes[filled..])?;
                    if n == 0 {
                        break;
                    }
                    filled += n;
                }
                if filled == 0 {
                    return Ok(sent);
                }
                gain.apply(&mut bytes[..filled]);
                sink.write(&bytes[..filled])?;
                sent = true;
            }
        })();
        if !matches!(streamed, Ok(true)) {
            let _ = child.kill();
        }
        let ok = child.wait()?.success();
        if !streamed? || !ok || !options.repeat {
            break;
        }
    }
    sink.drain()?;
    Ok(())
}

#[derive(Default)]
pub struct Sounds(HashMap<u64, Sender<Volume>>);
impl Sounds {
    pub fn start(&mut self, id: u64, options: Play, outbox: Outbox) -> Result<(), String> {
        if self.0.len() >= 32 {
            return Err("too many sounds".into());
        }
        let (sender, receiver) = mpsc::channel();
        self.0.insert(id, sender);
        thread::spawn(move || {
            if let Err(e) = play(options, receiver) {
                eprintln!("roof-extensions: sound: {e}");
            }
            outbox.send(Message::Event(id, "null".into()));
        });
        Ok(())
    }
    pub fn volume(&self, id: u64, change: Volume) {
        if let Some(sender) = self.0.get(&id) {
            let _ = sender.send(change);
        }
    }
    pub fn end(&mut self, id: u64) {
        self.0.remove(&id);
    }
}
