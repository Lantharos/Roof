use std::fs::File;
use std::io::Write;
use std::os::fd::AsFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use rustix::fs::{MemfdFlags, SealFlags, fcntl_add_seals, memfd_create};
use wayland_client::protocol::wl_buffer::{self, WlBuffer};
use wayland_client::protocol::wl_shm::Format;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle};

use crate::wallpaper::pictures::Pixels;
use crate::wallpaper::{Error, Wall};

pub(crate) struct Buffer {
    wl: WlBuffer,
    pub(crate) size: (u32, u32),
    attached: Arc<AtomicU32>,
}

impl Buffer {
    pub(crate) fn upload(wall: &Wall, pixels: &Pixels) -> Result<Self, Error> {
        let mut file = File::from(memfd_create(
            "wallpaper",
            MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING,
        )?);
        file.write_all(&pixels.data)?;
        fcntl_add_seals(&file, SealFlags::SHRINK)?;
        let length = i32::try_from(pixels.data.len())?;
        let pool = wall
            .desk
            .shm
            .create_pool(file.as_fd(), length, &wall.handle, ());
        let attached = Arc::new(AtomicU32::new(0));
        let wl = pool.create_buffer(
            0,
            pixels.size.0 as i32,
            pixels.size.1 as i32,
            pixels.size.0 as i32 * 4,
            Format::Xrgb8888,
            &wall.handle,
            attached.clone(),
        );
        pool.destroy();
        Ok(Self {
            wl,
            size: pixels.size,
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
