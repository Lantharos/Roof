use std::fs;
use std::path::Path;

use gstreamer as gst;
use gstreamer::prelude::*;

use crate::Error;

const ENCODER: &str = "videoconvert ! jpegenc quality=95 snapshot=true ! filesink name=file";
const TIMEOUT: gst::ClockTime = gst::ClockTime::from_seconds(30);

pub(crate) fn extract(uri: &str, path: &Path) -> Result<(), Error> {
    let partial = path.with_extension("part");
    let encoder = gst::parse::bin_from_description(ENCODER, true)?;
    encoder
        .by_name("file")
        .expect("the encoder ends in a file")
        .set_property("location", partial.to_string_lossy().as_ref());
    let pipeline = gst::ElementFactory::make("playbin3")
        .property("uri", uri)
        .property("video-sink", &encoder)
        .build()?;
    pipeline.set_property_from_str("flags", "video");
    pipeline.set_state(gst::State::Playing)?;
    let message = pipeline
        .bus()
        .expect("pipelines have a bus")
        .timed_pop_filtered(TIMEOUT, &[gst::MessageType::Eos, gst::MessageType::Error]);
    pipeline.set_state(gst::State::Null)?;
    match message.as_ref().map(|message| message.view()) {
        Some(gst::MessageView::Eos(_)) => Ok(fs::rename(partial, path)?),
        Some(gst::MessageView::Error(error)) => {
            let _ = fs::remove_file(&partial);
            Err(error.error().into())
        }
        _ => {
            let _ = fs::remove_file(&partial);
            Err(format!("{uri} took too long to play").into())
        }
    }
}
