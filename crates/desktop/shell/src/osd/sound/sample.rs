use std::path::Path;

use gst::prelude::*;
use gstreamer as gst;
use gstreamer_app::AppSink;
use libpulse_binding::sample::{Format, Spec};

const SECONDS: usize = 10;
const RATE: u32 = 48000;
const CHANNELS: u8 = 2;
const MAX_BYTES: usize = RATE as usize * CHANNELS as usize * size_of::<i16>() * SECONDS;

pub(super) struct Sample {
    pub(super) spec: Spec,
    pub(super) bytes: Vec<u8>,
}

pub(super) enum Error {
    Unplayable,
    TooLong,
}

pub(super) fn decode(path: &Path) -> Result<Sample, Error> {
    use Error::Unplayable;
    if !path.is_absolute() || !path.is_file() {
        return Err(Unplayable);
    }
    gst::init().map_err(|_| Unplayable)?;
    let pipeline = gst::parse::launch(
        "filesrc name=source ! decodebin caps=audio/x-raw ! audioconvert ! audioresample ! appsink name=audio sync=false max-buffers=2"
    ).map_err(|_| Unplayable)?.downcast::<gst::Pipeline>().map_err(|_| Unplayable)?;
    pipeline
        .by_name("source")
        .ok_or(Unplayable)?
        .set_property("location", path);
    let sink = pipeline
        .by_name("audio")
        .ok_or(Unplayable)?
        .downcast::<AppSink>()
        .map_err(|_| Unplayable)?;
    sink.set_caps(Some(
        &gst::Caps::builder("audio/x-raw")
            .field("format", "S16LE")
            .field("layout", "interleaved")
            .field("channels", i32::from(CHANNELS))
            .field("rate", RATE as i32)
            .build(),
    ));
    let sample = read(&pipeline, &sink);
    let _ = pipeline.set_state(gst::State::Null);
    sample
}

fn read(pipeline: &gst::Pipeline, sink: &AppSink) -> Result<Sample, Error> {
    use Error::Unplayable;
    pipeline
        .set_state(gst::State::Playing)
        .map_err(|_| Unplayable)?;
    let mut bytes = Vec::new();
    while let Some(sample) = sink.try_pull_sample(gst::ClockTime::from_seconds(2)) {
        let buffer = sample.buffer().ok_or(Unplayable)?;
        if bytes.len() + buffer.size() > MAX_BYTES {
            return Err(Error::TooLong);
        }
        let data = buffer.map_readable().map_err(|_| Unplayable)?;
        bytes.extend_from_slice(&data);
    }
    if bytes.is_empty() || !sink.is_eos() {
        return Err(Unplayable);
    }
    Ok(Sample {
        spec: Spec {
            format: Format::S16le,
            rate: RATE,
            channels: CHANNELS,
        },
        bytes,
    })
}
