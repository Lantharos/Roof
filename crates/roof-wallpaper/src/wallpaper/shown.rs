use std::rc::Rc;
use std::time::Instant;

use roof_wallpaper::{CROSSFADE, Fade, Layer, fit};
use wayland_client::protocol::wl_callback::{self, WlCallback};
use wayland_client::protocol::wl_subsurface::WlSubsurface;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::wp::alpha_modifier::v1::client::wp_alpha_modifier_surface_v1::WpAlphaModifierSurfaceV1;
use wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport;

use crate::wallpaper::Wall;
use crate::wallpaper::buffers::Buffer;

#[derive(Default)]
pub(crate) struct Shown {
    buffer: Option<Rc<Buffer>>,
    source: Option<fit::Rect>,
    fading: Option<Fading>,
}

struct Fading {
    surface: WlSurface,
    sub: WlSubsurface,
    viewport: WpViewport,
    alpha: WpAlphaModifierSurfaceV1,
    _buffer: Rc<Buffer>,
    fade: Fade,
}

impl Drop for Fading {
    fn drop(&mut self) {
        self.alpha.destroy();
        self.viewport.destroy();
        self.sub.destroy();
        self.surface.destroy();
    }
}

fn frame(viewport: &WpViewport, source: Option<fit::Rect>, size: (u32, u32)) {
    match source {
        Some([x, y, width, height]) => viewport.set_source(x, y, width, height),
        None => viewport.set_source(-1.0, -1.0, -1.0, -1.0),
    }
    viewport.set_destination(size.0 as i32, size.1 as i32);
}

impl Wall {
    pub(crate) fn show(
        &mut self,
        name: u32,
        buffer: Rc<Buffer>,
        source: Option<fit::Rect>,
        crossfade: bool,
    ) {
        let Some(layer) = self.layer(name) else {
            return;
        };
        let size = layer.size.expect("shown layers are configured");
        let main = layer.surface.clone();
        let viewport = layer.viewport.clone();
        let shown = self.shown.entry(name).or_default();
        let old = shown.buffer.replace(buffer.clone());
        let old_source = std::mem::replace(&mut shown.source, source);
        if let Some(old) = old {
            let fading = crossfade.then(|| {
                let surface = self.desk.compositor.create_surface(&self.handle, ());
                let sub = self
                    .desk
                    .subcompositor
                    .get_subsurface(&surface, &main, &self.handle, ());
                sub.set_desync();
                let viewport = self
                    .desk
                    .viewporter
                    .get_viewport(&surface, &self.handle, ());
                let alpha = self
                    .desk
                    .alpha_modifier
                    .get_surface(&surface, &self.handle, ());
                old.attach(&surface);
                frame(&viewport, old_source, size);
                surface.frame(&self.handle, name);
                surface.commit();
                Fading {
                    surface,
                    sub,
                    viewport,
                    alpha,
                    _buffer: old.clone(),
                    fade: Fade::new(1.0, 0.0, CROSSFADE),
                }
            });
            let shown = self.shown.get_mut(&name).expect("added above");
            shown.fading = fading.or(shown.fading.take());
            self.retired.push(old);
        }
        buffer.attach(&main);
        frame(&viewport, source, size);
        main.commit();
    }

    pub(crate) fn refocus(&mut self, name: u32, source: fit::Rect) {
        let Some(layer) = self.layer(name) else {
            return;
        };
        let (surface, viewport, size) = (
            layer.surface.clone(),
            layer.viewport.clone(),
            layer.size.expect("shown layers are configured"),
        );
        let Some(shown) = self.shown.get_mut(&name) else {
            return;
        };
        shown.source = Some(source);
        frame(&viewport, Some(source), size);
        surface.commit();
    }

    pub(crate) fn shows(&self, name: u32) -> bool {
        self.shown
            .get(&name)
            .is_some_and(|shown| shown.buffer.is_some())
    }

    pub(crate) fn forget(&mut self, name: u32) {
        if let Some(shown) = self.shown.remove(&name) {
            self.retired.extend(shown.buffer);
        }
    }

    pub(crate) fn sweep(&mut self) {
        self.retired
            .retain(|buffer| Rc::strong_count(buffer) > 1 || buffer.busy());
    }

    fn layer(&self, name: u32) -> Option<&Layer> {
        self.desk
            .screen(name)
            .and_then(|screen| screen.layer.as_ref())
            .filter(|layer| layer.size.is_some())
    }

    fn faded(&mut self, name: u32) {
        let now = Instant::now();
        let Some(shown) = self.shown.get_mut(&name) else {
            return;
        };
        let Some(fading) = &shown.fading else {
            return;
        };
        if fading.fade.done(now) {
            shown.fading = None;
            return;
        }
        let alpha = fading.fade.at(now);
        fading
            .alpha
            .set_multiplier((alpha.clamp(0.0, 1.0) * f64::from(u32::MAX)) as u32);
        fading.surface.frame(&self.handle, name);
        fading.surface.commit();
    }
}

impl Dispatch<WlCallback, u32> for Wall {
    fn event(
        wall: &mut Self,
        _: &WlCallback,
        event: wl_callback::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_callback::Event::Done { .. } = event {
            wall.faded(*name);
        }
    }
}

wayland_client::delegate_noop!(Wall: WlSubsurface);
