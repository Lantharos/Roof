use std::fs::File;
use std::io::{self, Seek};
use std::os::fd::AsFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use rustix::fs::{MemfdFlags, SealFlags, fcntl_add_seals, memfd_create};
use wayland_client::protocol::wl_buffer::{self, WlBuffer};
use wayland_client::protocol::wl_shm::Format;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle};

use crate::wallpaper::{Error, Wall};

const BYTES: u64 = 4;

/// A picture in memory shared with Kestrel.
pub(crate) struct Frame {
    pub(crate) size: (u32, u32),
    memory: File,
}

impl Frame {
    pub(crate) fn new(
        size: (u32, u32),
        fill: impl FnOnce(&mut File) -> io::Result<()>,
    ) -> io::Result<Self> {
        let mut memory = File::from(memfd_create(
            "wallpaper",
            MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING,
        )?);
        fill(&mut memory)?;
        let length = u64::from(size.0) * u64::from(size.1) * BYTES;
        if length == 0 || memory.metadata()?.len() != length {
            return Err(io::Error::other("the picture isn't complete"));
        }
        fcntl_add_seals(&memory, SealFlags::SHRINK)?;
        Ok(Self { size, memory })
    }

    pub(crate) fn share(&self) -> io::Result<Self> {
        Ok(Self {
            size: self.size,
            memory: self.memory.try_clone()?,
        })
    }

    pub(crate) fn copy_to(&self, file: &mut File) -> io::Result<()> {
        let mut memory = &self.memory;
        memory.rewind()?;
        io::copy(&mut memory, file).map(drop)
    }
}

pub(crate) struct Buffer {
    wl: WlBuffer,
    pub(crate) size: (u32, u32),
    attached: Arc<AtomicU32>,
}

impl Buffer {
    pub(crate) fn new(wall: &Wall, frame: &Frame) -> Result<Self, Error> {
        let length = i32::try_from(frame.memory.metadata()?.len())?;
        let pool = wall
            .desk
            .shm
            .create_pool(frame.memory.as_fd(), length, &wall.handle, ());
        let attached = Arc::new(AtomicU32::new(0));
        let wl = pool.create_buffer(
            0,
            frame.size.0 as i32,
            frame.size.1 as i32,
            frame.size.0 as i32 * 4,
            Format::Xrgb8888,
            &wall.handle,
            attached.clone(),
        );
        pool.destroy();
        Ok(Self {
            wl,
            size: frame.size,
            attached,
        })
    }

    pub(crate) fn attach(&self, surface: &WlSurface) {
        surface.attach(Some(&self.wl), 0, 0);
        surface.damage_buffer(0, 0, i32::MAX, i32::MAX);
        self.attached.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn busy(&self) -> bool {
        self.attached.load(Ordering::Relaxed) > 0
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.wl.destroy();
    }
}

impl Dispatch<WlBuffer, Arc<AtomicU32>> for Wall {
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

wayland_client::delegate_noop!(Wall: WlShmPool);
