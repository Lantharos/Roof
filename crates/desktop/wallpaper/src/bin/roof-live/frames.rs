use std::os::fd::{BorrowedFd, RawFd};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_allocators::{FdMemory, ShmAllocator};
use gstreamer_video as gst_video;
use wayland_client::protocol::wl_buffer::{self, WlBuffer};
use wayland_client::protocol::wl_shm::Format;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_buffer_params_v1::{self, Flags, ZwpLinuxBufferParamsV1},
    zwp_linux_dmabuf_v1::{self, ZwpLinuxDmabufV1},
};

use crate::color::Color;
use crate::pipeline::NV12;
use crate::{Error, Live};

const CACHED: usize = 16;

type Key = (u64, u64, usize);

struct Cached {
    key: Key,
    wl: WlBuffer,
    attached: Arc<AtomicU32>,
}

impl Drop for Cached {
    fn drop(&mut self) {
        self.wl.destroy();
    }
}

#[derive(Clone)]
pub(crate) struct Frame {
    _sample: gst::Sample,
    pub(crate) size: (u32, u32),
    pub(crate) time: gst::ClockTime,
    pub(crate) color: Color,
    key: Key,
}

#[derive(Default)]
pub(crate) struct Frames {
    cached: Vec<Cached>,
    held: Vec<Frame>,
}

fn identity(fd: RawFd, offset: usize) -> Option<Key> {
    let stat = rustix::fs::fstat(unsafe { BorrowedFd::borrow_raw(fd) }).ok()?;
    Some((stat.st_dev, stat.st_ino, offset))
}

impl Frames {
    pub(crate) fn wrap(
        &mut self,
        live: &Live,
        sample: gst::Sample,
        pool: Option<&gst::BufferPool>,
    ) -> Result<Frame, Error> {
        let caps = sample.caps().ok_or("frames come with caps")?.to_owned();
        let segment = sample
            .segment()
            .and_then(|segment| segment.downcast_ref::<gst::ClockTime>().cloned());
        let buffer = sample.buffer().ok_or("samples carry frames")?;
        let time = segment
            .zip(buffer.pts())
            .and_then(|(segment, pts)| segment.to_running_time(pts))
            .unwrap_or(gst::ClockTime::ZERO);
        let dmabuf = caps.features(0).is_some_and(|features| {
            features.contains(gstreamer_allocators::CAPS_FEATURE_MEMORY_DMABUF)
        });
        let (sample, key, info) = if dmabuf {
            let (key, info) = self.dmabuf(live, &sample, &caps)?;
            (sample, key, info)
        } else {
            let sample = owned_by_pool(sample, &caps, pool)?;
            let (key, info) = self.shm(live, &sample, &caps)?;
            (sample, key, info)
        };
        Ok(Frame {
            _sample: sample,
            size: (info.width(), info.height()),
            time,
            color: Color::of(&info),
            key,
        })
    }

    fn remember(&mut self, key: Key, wl: WlBuffer, attached: Arc<AtomicU32>) {
        self.cached.push(Cached { key, wl, attached });
        if self.cached.len() > CACHED
            && let Some(index) = self.cached.iter().position(|cached| {
                cached.attached.load(Ordering::Relaxed) == 0
                    && !self.held.iter().any(|frame| frame.key == cached.key)
            })
        {
            self.cached.remove(index);
        }
    }

    fn shm(
        &mut self,
        live: &Live,
        sample: &gst::Sample,
        caps: &gst::Caps,
    ) -> Result<(Key, gst_video::VideoInfo), Error> {
        let info = gst_video::VideoInfo::from_caps(caps)?;
        let buffer = sample.buffer().expect("checked above");
        let memory = buffer.peek_memory(0);
        let fd_memory = memory
            .downcast_memory_ref::<FdMemory>()
            .ok_or("shared frames live in shared memory")?;
        let fd = fd_memory.fd();
        let [(stride, offset), _] = planes(buffer, &info);
        let start = memory.offset() + offset;
        let key = identity(fd, start).ok_or("frames have a file")?;
        let (width, height) = whole_chroma(&info);
        if !self.cached.iter().any(|cached| cached.key == key) {
            let length = i32::try_from(memory.maxsize() + memory.offset())?;
            let pool = live.desk.shm.create_pool(
                unsafe { BorrowedFd::borrow_raw(fd) },
                length,
                &live.handle,
                (),
            );
            let attached = Arc::new(AtomicU32::new(0));
            let wl = pool.create_buffer(
                i32::try_from(start)?,
                width,
                height,
                stride,
                Format::Nv12,
                &live.handle,
                attached.clone(),
            );
            pool.destroy();
            self.remember(key, wl, attached);
        }
        Ok((key, info))
    }

    fn dmabuf(
        &mut self,
        live: &Live,
        sample: &gst::Sample,
        caps: &gst::Caps,
    ) -> Result<(Key, gst_video::VideoInfo), Error> {
        let drm = gst_video::VideoInfoDmaDrm::from_caps(caps)?;
        let modifier = drm.modifier();
        let info = drm.to_video_info()?;
        let buffer = sample.buffer().expect("checked above");
        let mut key = None;
        let mut files = Vec::with_capacity(2);
        for (stride, offset) in planes(buffer, &info) {
            let (memories, start) = buffer
                .find_memory(offset..offset + 1)
                .ok_or("frames hold every plane")?;
            let memory = buffer.peek_memory(memories.start);
            let fd = memory
                .downcast_memory_ref::<FdMemory>()
                .ok_or("dmabuf frames carry a file")?
                .fd();
            let start = memory.offset() + start;
            if key.is_none() {
                key = identity(fd, start);
            }
            files.push((fd, u32::try_from(start)?, u32::try_from(stride)?));
        }
        let key = key.ok_or("frames have a file")?;
        if !self.cached.iter().any(|cached| cached.key == key) {
            let dmabuf = live
                .dmabuf
                .as_ref()
                .ok_or("the compositor takes no dmabufs")?;
            let params = dmabuf.create_params(&live.handle, ());
            for (plane, (fd, start, stride)) in files.into_iter().enumerate() {
                params.add(
                    unsafe { BorrowedFd::borrow_raw(fd) },
                    plane as u32,
                    start,
                    stride,
                    (modifier >> 32) as u32,
                    modifier as u32,
                );
            }
            let (width, height) = whole_chroma(&info);
            let attached = Arc::new(AtomicU32::new(0));
            let wl = params.create_immed(
                width,
                height,
                drm.fourcc(),
                Flags::empty(),
                &live.handle,
                attached.clone(),
            );
            params.destroy();
            self.remember(key, wl, attached);
        }
        Ok((key, info))
    }

    pub(crate) fn attach(
        &mut self,
        frame: &Frame,
        surface: &wayland_client::protocol::wl_surface::WlSurface,
    ) {
        let Some(cached) = self.cached.iter().find(|cached| cached.key == frame.key) else {
            return;
        };
        surface.attach(Some(&cached.wl), 0, 0);
        surface.damage_buffer(0, 0, i32::MAX, i32::MAX);
        cached.attached.fetch_add(1, Ordering::Relaxed);
        self.held.push(frame.clone());
    }

    pub(crate) fn sweep(&mut self) {
        let busy: Vec<Key> = self
            .cached
            .iter()
            .filter(|cached| cached.attached.load(Ordering::Relaxed) > 0)
            .map(|cached| cached.key)
            .collect();
        self.held.retain(|frame| busy.contains(&frame.key));
    }
}

fn planes(buffer: &gst::BufferRef, info: &gst_video::VideoInfo) -> [(i32, usize); 2] {
    let (strides, offsets) = match buffer.meta::<gst_video::VideoMeta>() {
        Some(meta) => (meta.stride().to_vec(), meta.offset().to_vec()),
        None => (info.stride().to_vec(), info.offset().to_vec()),
    };
    [(strides[0], offsets[0]), (strides[1], offsets[1])]
}

fn whole_chroma(info: &gst_video::VideoInfo) -> (i32, i32) {
    (
        info.width().next_multiple_of(2) as i32,
        info.height().next_multiple_of(2) as i32,
    )
}

fn packed(buffer: &gst::BufferRef, info: &gst_video::VideoInfo) -> bool {
    let [(stride, start), (chroma_stride, chroma)] = planes(buffer, info);
    let (_, height) = whole_chroma(info);
    chroma_stride == stride && chroma == start + stride as usize * height as usize
}

fn owned_by_pool(
    sample: gst::Sample,
    caps: &gst::Caps,
    pool: Option<&gst::BufferPool>,
) -> Result<gst::Sample, Error> {
    let buffer = sample.buffer().ok_or("samples carry frames")?;
    let info = gst_video::VideoInfo::from_caps(caps)?;
    let shared = buffer.n_memory() == 1
        && packed(buffer, &info)
        && buffer
            .peek_memory(0)
            .allocator()
            .is_some_and(|allocator| Some(allocator) == ShmAllocator::get().as_ref());
    if shared {
        return Ok(sample);
    }
    let pool = pool.ok_or("frames arrived before their memory was offered")?;
    if !pool.is_active() {
        pool.set_active(true)?;
    }
    let mut copy = pool.acquire_buffer(None)?;
    {
        let target = copy.get_mut().ok_or("new buffers are writable")?;
        let from = gst_video::VideoFrameRef::from_buffer_ref_readable(buffer, &info)?;
        let mut to = gst_video::VideoFrameRef::from_buffer_ref_writable(target, &info)?;
        from.copy(&mut to)?;
        drop(to);
        target.set_pts(buffer.pts());
    }
    Ok(gst::Sample::builder()
        .buffer(&copy)
        .caps(caps)
        .segment(sample.segment().ok_or("frames come with a segment")?)
        .build())
}

impl Dispatch<WlBuffer, Arc<AtomicU32>> for Live {
    fn event(
        _: &mut Self,
        _: &WlBuffer,
        event: wl_buffer::Event,
        attached: &Arc<AtomicU32>,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_buffer::Event::Release = event {
            attached.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

impl Dispatch<ZwpLinuxDmabufV1, ()> for Live {
    fn event(
        live: &mut Self,
        _: &ZwpLinuxDmabufV1,
        event: zwp_linux_dmabuf_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwp_linux_dmabuf_v1::Event::Modifier {
            format,
            modifier_hi,
            modifier_lo,
        } = event
            && format == NV12
        {
            live.modifiers
                .push((u64::from(modifier_hi) << 32) | u64::from(modifier_lo));
        }
    }
}

impl Dispatch<ZwpLinuxBufferParamsV1, ()> for Live {
    fn event(
        _: &mut Self,
        _: &ZwpLinuxBufferParamsV1,
        event: zwp_linux_buffer_params_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwp_linux_buffer_params_v1::Event::Failed = event {
            eprintln!("roof-live: the compositor refused a frame");
        }
    }
}

wayland_client::delegate_noop!(Live: WlShmPool);
