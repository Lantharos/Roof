use std::thread;

use gstreamer as gst;
use gstreamer::prelude::*;

const FRAMERATE: u32 = 30;
const MOST_THREADS: usize = 64;

pub(crate) struct Pipeline {
    pub(crate) id: &'static str,
    pub(crate) extension: &'static str,
    encoder: &'static str,
    pub(crate) sound: bool,
}

const MP4: &str = "mp4mux fragment-duration=500 fragment-mode=first-moov-then-finalise";
const WEBM: &str = "webmmux";

const VIDEO: [(&str, &str, &str); 5] = [
    (
        "hwenc-dmabuf-h264-vaapi-lp",
        "mp4",
        "capsfilter caps=video/x-raw(memory:DMABuf),format=DMA_DRM,max-framerate=%F/1 ! vapostproc ! vah264lpenc rate-control=vbr bitrate=2048 target-percentage=50 ! queue ! h264parse",
    ),
    (
        "hwenc-dmabuf-h264-vaapi",
        "mp4",
        "capsfilter caps=video/x-raw(memory:DMABuf),format=DMA_DRM,max-framerate=%F/1 ! vapostproc ! vah264enc rate-control=vbr bitrate=2048 target-percentage=50 ! queue ! h264parse",
    ),
    (
        "hwenc-memfd-h264-nvenc",
        "mp4",
        "capsfilter caps=video/x-raw,max-framerate=%F/1 ! nvh264enc preset=p1 rc-mode=constqp qp-const-i=26 qp-const-p=26 qp-const-b=26 ! queue ! h264parse",
    ),
    (
        "swenc-memfd-h264-x264",
        "mp4",
        "capsfilter caps=video/x-raw,max-framerate=%F/1 ! videoconvertscale method=nearest-neighbour add-borders=false chroma-mode=none dither=none matrix-mode=output-only n-threads=%T ! video/x-raw,format=I420,width=[2,16384,2],height=[2,16384,2],pixel-aspect-ratio=1/1 ! queue ! x264enc speed-preset=ultrafast pass=quant quantizer=26 threads=%T ! queue ! h264parse",
    ),
    (
        "swenc-memfd-vp8-vp8enc",
        "webm",
        "capsfilter caps=video/x-raw,max-framerate=%F/1 ! videoconvert chroma-mode=none dither=none matrix-mode=output-only n-threads=%T ! queue ! vp8enc cpu-used=16 max-quantizer=17 deadline=1 keyframe-mode=disabled threads=%T static-threshold=1000 buffer-size=20000 ! queue",
    ),
];

const DESKTOP_SOUND: &str = "pulsesrc device=@DEFAULT_MONITOR@ do-timestamp=true provide-clock=false ! queue ! audioconvert ! audioresample ! audio/x-raw,channels=2 ! opusenc bitrate=160000 ! queue ! mux.";

fn found(element: &str) -> bool {
    gst::ElementFactory::find(element).is_some()
}

pub(crate) fn supported() -> bool {
    gst::init().is_ok()
        && [
            "pipewiresrc",
            "filesink",
            "videoconvert",
            "vp8enc",
            "webmmux",
        ]
        .into_iter()
        .all(found)
}

pub(crate) fn candidates() -> Vec<Pipeline> {
    let sound = ["pulsesrc", "opusenc"].into_iter().all(found);
    [true, false]
        .into_iter()
        .filter(|with_sound| sound || !with_sound)
        .flat_map(|with_sound| {
            VIDEO.map(|(id, extension, encoder)| Pipeline {
                id,
                extension,
                encoder,
                sound: with_sound,
            })
        })
        .collect()
}

impl Pipeline {
    pub(crate) fn launch(
        &self,
        serial: &str,
        file: &str,
    ) -> Result<gst::Element, gst::glib::Error> {
        let threads = thread::available_parallelism()
            .map_or(1, |count| count.get())
            .min(MOST_THREADS)
            .to_string();
        let encoder = self
            .encoder
            .replace("%T", &threads)
            .replace("%F", &FRAMERATE.to_string());
        let mux = if self.extension == "mp4" { MP4 } else { WEBM };
        let sound = if self.sound { DESKTOP_SOUND } else { "" };
        let description = format!(
            "pipewiresrc name=src do-timestamp=true keepalive-time=1000 resend-last=true ! {encoder} ! {mux} name=mux ! filesink name=file {sound}"
        );
        let pipeline = gst::parse::launch_full(&description, None, gst::ParseFlags::FATAL_ERRORS)?
            .downcast::<gst::Bin>()
            .expect("a launched pipeline is a bin");
        pipeline
            .by_name("src")
            .expect("the pipeline names its pipewire source")
            .set_property("target-object", serial);
        pipeline
            .by_name("file")
            .expect("the pipeline names its file sink")
            .set_property("location", file);
        Ok(pipeline.upcast())
    }
}
