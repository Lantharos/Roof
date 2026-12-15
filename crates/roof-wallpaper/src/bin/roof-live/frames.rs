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
        let (sample, key, size) = if dmabuf {
            let (key, size) = self.dmabuf(live, &sample, &caps)?;
            (sample, key, size)
        } else {
            let sample = owned_by_pool(sample, &caps, pool)?;
            let (key, size) = self.shm(live, &sample, &caps)?;
            (sample, key, size)
        };
        Ok(Frame {
            _sample: sample,
            size,
            time,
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
    ) -> Result<(Key, (u32, u32)), Error> {
        let info = gst_video::VideoInfo::from_caps(caps)?;
        let buffer = sample.buffer().expect("checked above");
        let memory = buffer.peek_memory(0);
        let fd_memory = memory
            .downcast_memory_ref::<FdMemory>()
            .ok_or("shared frames live in shared memory")?;
        let fd = fd_memory.fd();
        let (stride, offset) = match buffer.meta::<gst_video::VideoMeta>() {
            Some(meta) => (meta.stride()[0], meta.offset()[0]),
            None => (info.stride()[0], info.offset()[0]),
        };
        let start = memory.offset() + offset;
        let key = identity(fd, start).ok_or("frames have a file")?;
        let size = (info.width(), info.height());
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
                size.0 as i32,
                size.1 as i32,
                stride,
                Format::Xrgb8888,
                &live.handle,
                attached.clone(),
            );
            pool.destroy();
            self.remember(key, wl, attached);
        }
        Ok((key, size))
    }

    fn dmabuf(
        &mut self,
        live: &Live,
        sample: &gst::Sample,
        caps: &gst::Caps,
    ) -> Result<(Key, (u32, u32)), Error> {
        let info = gst_video::VideoInfoDmaDrm::from_caps(caps)?;
        let buffer = sample.buffer().expect("checked above");
        let meta = buffer.meta::<gst_video::VideoMeta>();
        let (stride, offset) = match &meta {
            Some(meta) => (meta.stride()[0], meta.offset()[0]),
            None => (info.stride()[0], info.offset()[0]),
        };
        let memory = buffer.peek_memory(0);
        let fd = memory
            .downcast_memory_ref::<FdMemory>()
            .ok_or("dmabuf frames carry a file")?
            .fd();
        let start = memory.offset() + offset;
        let key = identity(fd, start).ok_or("frames have a file")?;
        let size = (info.width(), info.height());
        if !self.cached.iter().any(|cached| cached.key == key) {
            let dmabuf = live
                .dmabuf
                .as_ref()
                .ok_or("the compositor takes no dmabufs")?;
            let params = dmabuf.create_params(&live.handle, ());
            let modifier = info.modifier();
            params.add(
                unsafe { BorrowedFd::borrow_raw(fd) },
                0,
                u32::try_from(start)?,
                u32::try_from(stride)?,
                (modifier >> 32) as u32,
                modifier as u32,
            );
            let attached = Arc::new(AtomicU32::new(0));
            let wl = params.create_immed(
                size.0 as i32,
                size.1 as i32,
                info.fourcc(),
                Flags::empty(),
                &live.handle,
                attached.clone(),
            );
            params.destroy();
            self.remember(key, wl, attached);
        }
        Ok((key, size))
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

fn owned_by_pool(
    sample: gst::Sample,
    caps: &gst::Caps,
    pool: Option<&gst::BufferPool>,
) -> Result<gst::Sample, Error> {
    let buffer = sample.buffer().ok_or("samples carry frames")?;
    let shared = buffer.n_memory() == 1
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
    let info = gst_video::VideoInfo::from_caps(caps)?;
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
        const XR24: u32 = u32::from_le_bytes(*b"XR24");
        const XB24: u32 = u32::from_le_bytes(*b"XB24");
        if let zwp_linux_dmabuf_v1::Event::Modifier {
            format,
            modifier_hi,
            modifier_lo,
        } = event
            && (format == XR24 || format == XB24)
        {
            live.modifiers.push((
                format,
                (u64::from(modifier_hi) << 32) | u64::from(modifier_lo),
            ));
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
