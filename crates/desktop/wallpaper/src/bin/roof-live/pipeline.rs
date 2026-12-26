use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::{Arc, Mutex};
use std::thread;

use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_allocators::ShmAllocator;
use gstreamer_app::{AppSink, AppSinkCallbacks};
use gstreamer_video as gst_video;
use rustix::pipe::{PipeFlags, pipe_with};
use wallpaper::wake;

use crate::{Error, cuda};

const QUEUED: u32 = 3;
const POOLED: u32 = 6;
const ON_PROCESSOR: &str = "videoconvert";
const CONVERT_THREADS: usize = 4;
const SHARED: &str = "video/x-raw, format=NV12";
pub(crate) const NV12: u32 = u32::from_le_bytes(*b"NV12");

struct Chain {
    convert: &'static str,
    upload: Option<&'static str>,
    download: Option<&'static str>,
}

fn chain() -> Chain {
    let exists = |name| gst::ElementFactory::find(name).is_some();
    if exists("cudaconvertscale") && exists("cudadownload") {
        Chain {
            convert: "cudaconvertscale",
            upload: Some("cudaupload"),
            download: Some("cudadownload"),
        }
    } else if exists("vapostproc") {
        Chain {
            convert: "vapostproc",
            upload: None,
            download: None,
        }
    } else {
        Chain {
            convert: ON_PROCESSOR,
            upload: None,
            download: None,
        }
    }
}

fn sink_caps(dmabuf: &[u64]) -> gst::Caps {
    let caps: gst::Caps = SHARED.parse().expect("the caps are written correctly");
    if !dmabuf.is_empty() {
        let formats: Vec<String> = dmabuf
            .iter()
            .map(|&modifier| gst_video::dma_drm_fourcc_to_string(NV12, modifier).into())
            .collect();
        let mut drm = gst::Caps::builder("video/x-raw")
            .features([gstreamer_allocators::CAPS_FEATURE_MEMORY_DMABUF])
            .field("format", "DMA_DRM")
            .field("drm-format", gst::List::new(formats))
            .build();
        drm.merge(caps);
        return drm;
    }
    caps
}

#[derive(Default)]
pub(crate) struct Pool {
    pub(crate) pool: Option<gst::BufferPool>,
}

fn offer(query: &mut gst::query::Allocation, pool: &Mutex<Pool>) -> bool {
    let (Some(caps), _) = query.get() else {
        return false;
    };
    if caps
        .features(0)
        .is_some_and(|features| !features.contains(gst::CAPS_FEATURE_MEMORY_SYSTEM_MEMORY))
    {
        return false;
    }
    let caps = caps.to_owned();
    let Ok(info) = gst_video::VideoInfo::from_caps(&caps) else {
        return false;
    };
    let shm = gst_video::VideoBufferPool::new();
    let mut config = shm.config();
    config.set_params(Some(&caps), info.size() as u32, POOLED, 0);
    let Some(allocator) = ShmAllocator::get() else {
        return false;
    };
    config.set_allocator(Some(&allocator), None);
    config.add_option(gst_video::BUFFER_POOL_OPTION_VIDEO_META.as_ref());
    if shm.set_config(config).is_err() {
        return false;
    }
    query.add_allocation_pool(Some(&shm), info.size() as u32, POOLED, 0);
    query.add_allocation_param(Some(&allocator), gst::AllocationParams::default());
    query.add_allocation_meta::<gst_video::VideoMeta>(None);
    pool.lock().expect("never poisoned").pool = Some(shm.upcast());
    true
}

pub(crate) struct Player {
    pipeline: gst::Element,
    sink: AppSink,
    woken: OwnedFd,
    pub(crate) pool: Arc<Mutex<Pool>>,
    prerolled: bool,
    released: bool,
    position: gst::ClockTime,
}

impl Player {
    pub(crate) fn new(
        uri: &str,
        dmabuf: &[u64],
        largest: Arc<Mutex<(u32, u32)>>,
    ) -> Result<Self, Error> {
        let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
        let wake = Arc::new(wake);
        let chain = chain();
        let sink = AppSink::builder()
            .caps(&sink_caps(if chain.download.is_some() {
                &[]
            } else {
                dmabuf
            }))
            .max_buffers(QUEUED)
            .drop(false)
            .sync(false)
            .build();
        let pool = Arc::new(Mutex::new(Pool::default()));
        let notify = wake.clone();
        let offered = pool.clone();
        sink.set_callbacks(
            AppSinkCallbacks::builder()
                .new_sample(move |_| {
                    let _ = rustix::io::write(&*notify, &[1]);
                    Ok(gst::FlowSuccess::Ok)
                })
                .propose_allocation(move |_, query| offer(query, &offered))
                .build(),
        );
        let bin = gst::Bin::new();
        let convert = gst::ElementFactory::make(chain.convert).build()?;
        if chain.convert == ON_PROCESSOR {
            let threads = thread::available_parallelism()?.get().min(CONVERT_THREADS);
            convert.set_property("n-threads", threads as u32);
        }
        let mut elements: Vec<gst::Element> = Vec::new();
        if let Some(upload) = chain.upload {
            elements.push(gst::ElementFactory::make(upload).build()?);
        }
        elements.push(convert.clone());
        if chain.convert != ON_PROCESSOR {
            let size = gst::ElementFactory::make("capsfilter").build()?;
            limit(&convert, &size, largest);
            elements.push(size);
        }
        if let Some(download) = chain.download {
            elements.push(gst::ElementFactory::make(download).build()?);
        }
        elements.push(sink.clone().upcast());
        bin.add_many(&elements)?;
        gst::Element::link_many(&elements)?;
        let first = elements[0]
            .static_pad("sink")
            .expect("converters take video");
        bin.add_pad(&gst::GhostPad::with_target(&first)?)?;
        let pipeline = gst::ElementFactory::make("playbin3")
            .property("uri", uri)
            .property("video-sink", &bin)
            .build()?;
        pipeline.set_property_from_str("flags", "video");
        let bus = pipeline.bus().expect("pipelines have a bus");
        bus.set_sync_handler(move |_, message| {
            if let gst::MessageView::NeedContext(request) = message.view() {
                cuda::answer(request);
            } else {
                let _ = rustix::io::write(&*wake, &[1]);
            }
            gst::BusSyncReply::Pass
        });
        pipeline.set_state(gst::State::Playing)?;
        Ok(Self {
            pipeline,
            sink,
            woken,
            pool,
            prerolled: false,
            released: false,
            position: gst::ClockTime::ZERO,
        })
    }

    pub(crate) fn fd(&self) -> BorrowedFd<'_> {
        self.woken.as_fd()
    }

    pub(crate) fn pull(&self) -> Option<gst::Sample> {
        self.sink.try_pull_sample(gst::ClockTime::ZERO)
    }

    pub(crate) fn heard(&mut self) -> Result<(), Error> {
        wake::drain(&self.woken);
        let bus = self.pipeline.bus().expect("pipelines have a bus");
        while let Some(message) = bus.pop() {
            match message.view() {
                gst::MessageView::AsyncDone(_) if !self.prerolled => {
                    self.prerolled = true;
                    self.seek(self.position, gst::SeekFlags::FLUSH)?;
                }
                gst::MessageView::SegmentDone(_) => {
                    self.seek(gst::ClockTime::ZERO, gst::SeekFlags::empty())?;
                }
                gst::MessageView::Error(error) => return Err(error.error().into()),
                _ => {}
            }
        }
        Ok(())
    }

    fn seek(&self, position: gst::ClockTime, flags: gst::SeekFlags) -> Result<(), Error> {
        self.pipeline.seek(
            1.0,
            flags | gst::SeekFlags::SEGMENT,
            gst::SeekType::Set,
            position,
            gst::SeekType::None,
            gst::ClockTime::NONE,
        )?;
        Ok(())
    }

    pub(crate) fn released(&self) -> bool {
        self.released
    }

    pub(crate) fn release(&mut self) -> Result<(), Error> {
        if self.released {
            return Ok(());
        }
        self.position = self
            .pipeline
            .query_position::<gst::ClockTime>()
            .unwrap_or(gst::ClockTime::ZERO);
        self.pipeline.set_state(gst::State::Null)?;
        self.prerolled = false;
        self.released = true;
        Ok(())
    }

    pub(crate) fn resume(&mut self) -> Result<(), Error> {
        if self.released {
            self.released = false;
            self.pipeline.set_state(gst::State::Playing)?;
        }
        Ok(())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

fn whole_chroma(side: f64) -> i32 {
    (side / 2.0).ceil() as i32 * 2
}

fn limit(convert: &gst::Element, size: &gst::Element, largest: Arc<Mutex<(u32, u32)>>) {
    let size = size.clone();
    convert
        .static_pad("sink")
        .expect("converters take video")
        .add_probe(gst::PadProbeType::EVENT_DOWNSTREAM, move |_, probe| {
            let Some(gst::PadProbeData::Event(event)) = &probe.data else {
                return gst::PadProbeReturn::Ok;
            };
            let gst::EventView::Caps(caps) = event.view() else {
                return gst::PadProbeReturn::Ok;
            };
            let Some(structure) = caps.caps().structure(0) else {
                return gst::PadProbeReturn::Ok;
            };
            let (Ok(width), Ok(height)) = (
                structure.get::<i32>("width"),
                structure.get::<i32>("height"),
            ) else {
                return gst::PadProbeReturn::Ok;
            };
            let (screen_width, screen_height) = *largest.lock().expect("never poisoned");
            let scale = (f64::from(screen_width) / f64::from(width))
                .max(f64::from(screen_height) / f64::from(height));
            let wanted = if scale < 1.0 {
                gst::Caps::builder("video/x-raw")
                    .any_features()
                    .field("width", whole_chroma(f64::from(width) * scale))
                    .field("height", whole_chroma(f64::from(height) * scale))
                    .field("pixel-aspect-ratio", gst::Fraction::new(1, 1))
                    .build()
            } else {
                gst::Caps::new_any()
            };
            size.set_property("caps", &wanted);
            gst::PadProbeReturn::Ok
        });
}
