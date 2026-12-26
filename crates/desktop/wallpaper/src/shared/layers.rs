use wayland_client::globals::{BindError, GlobalList, GlobalListContents};
use wayland_client::protocol::wl_output::{self, Transform, WlOutput};
use wayland_client::protocol::wl_region::WlRegion;
use wayland_client::protocol::{
    wl_compositor::WlCompositor, wl_registry, wl_shm::WlShm, wl_subcompositor::WlSubcompositor,
    wl_surface::WlSurface,
};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum};
use wayland_protocols::wp::alpha_modifier::v1::client::{
    wp_alpha_modifier_surface_v1::WpAlphaModifierSurfaceV1, wp_alpha_modifier_v1::WpAlphaModifierV1,
};
use wayland_protocols::wp::viewporter::client::{
    wp_viewport::WpViewport, wp_viewporter::WpViewporter,
};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1,
    zxdg_output_v1::{self, ZxdgOutputV1},
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer as Level, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScreenChange {
    Changed(u32),
    Removed(u32),
    Configured(u32),
}

pub struct Layer {
    pub surface: WlSurface,
    role: ZwlrLayerSurfaceV1,
    pub viewport: WpViewport,
    alpha: WpAlphaModifierSurfaceV1,
    pub size: Option<(u32, u32)>,
}

impl Layer {
    pub fn set_alpha(&self, alpha: f64) {
        self.alpha
            .set_multiplier((alpha.clamp(0.0, 1.0) * f64::from(u32::MAX)) as u32);
    }

    pub fn place(&self, size: Option<(u32, u32)>) {
        let (anchor, (width, height)) = match size {
            Some(size) => (Anchor::empty(), size),
            None => (Anchor::all(), (0, 0)),
        };
        self.role.set_anchor(anchor);
        self.role.set_size(width, height);
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        self.alpha.destroy();
        self.viewport.destroy();
        self.role.destroy();
        self.surface.destroy();
    }
}

const UNKNOWN_REFRESH: u32 = 60_000;

pub struct Screen {
    pub name: u32,
    output: WlOutput,
    xdg: ZxdgOutputV1,
    pub position: (i32, i32),
    pub logical: (i32, i32),
    mode: (i32, i32),
    refresh: i32,
    transform: Transform,
    pub layer: Option<Layer>,
}

impl Screen {
    pub fn physical(&self) -> (u32, u32) {
        let (width, height) = (self.mode.0.max(1) as u32, self.mode.1.max(1) as u32);
        match self.transform {
            Transform::_90 | Transform::_270 | Transform::Flipped90 | Transform::Flipped270 => {
                (height, width)
            }
            _ => (width, height),
        }
    }

    pub fn rect(&self) -> [f64; 4] {
        [
            f64::from(self.position.0),
            f64::from(self.position.1),
            f64::from(self.logical.0.max(1)),
            f64::from(self.logical.1.max(1)),
        ]
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        self.layer = None;
        self.xdg.destroy();
        self.output.release();
    }
}

pub struct Desk {
    pub compositor: WlCompositor,
    pub subcompositor: WlSubcompositor,
    pub shm: WlShm,
    pub viewporter: WpViewporter,
    pub alpha_modifier: WpAlphaModifierV1,
    layer_shell: ZwlrLayerShellV1,
    outputs: ZxdgOutputManagerV1,
    pub screens: Vec<Screen>,
    pub changes: Vec<ScreenChange>,
}

pub trait Shell:
    AsMut<Desk>
    + Dispatch<wl_registry::WlRegistry, GlobalListContents>
    + Dispatch<WlOutput, u32>
    + Dispatch<ZxdgOutputV1, u32>
    + Dispatch<ZwlrLayerSurfaceV1, u32>
    + Dispatch<WlCompositor, ()>
    + Dispatch<WlSubcompositor, ()>
    + Dispatch<WlShm, ()>
    + Dispatch<WlSurface, ()>
    + Dispatch<WlRegion, ()>
    + Dispatch<WpViewporter, ()>
    + Dispatch<WpViewport, ()>
    + Dispatch<WpAlphaModifierV1, ()>
    + Dispatch<WpAlphaModifierSurfaceV1, ()>
    + Dispatch<ZwlrLayerShellV1, ()>
    + Dispatch<ZxdgOutputManagerV1, ()>
    + 'static
{
}

impl Desk {
    pub fn new<S: Shell>(globals: &GlobalList, handle: &QueueHandle<S>) -> Result<Self, BindError> {
        let mut desk = Self {
            compositor: globals.bind(handle, 4..=6, ())?,
            subcompositor: globals.bind(handle, 1..=1, ())?,
            shm: globals.bind(handle, 1..=2, ())?,
            viewporter: globals.bind(handle, 1..=1, ())?,
            alpha_modifier: globals.bind(handle, 1..=1, ())?,
            layer_shell: globals.bind(handle, 1..=4, ())?,
            outputs: globals.bind(handle, 3..=3, ())?,
            screens: Vec::new(),
            changes: Vec::new(),
        };
        let registry = globals.registry();
        globals.contents().with_list(|list| {
            for global in list
                .iter()
                .filter(|global| global.interface == WlOutput::interface().name)
            {
                desk.add_screen(registry, global.name, global.version, handle);
            }
        });
        Ok(desk)
    }

    pub fn fastest_refresh(&self) -> u32 {
        self.screens
            .iter()
            .filter_map(|screen| u32::try_from(screen.refresh).ok())
            .max()
            .filter(|&refresh| refresh > 0)
            .unwrap_or(UNKNOWN_REFRESH)
    }

    fn add_screen<S: Shell>(
        &mut self,
        registry: &wl_registry::WlRegistry,
        name: u32,
        version: u32,
        handle: &QueueHandle<S>,
    ) {
        let output: WlOutput = registry.bind(name, version.min(4), handle, name);
        let xdg = self.outputs.get_xdg_output(&output, handle, name);
        self.screens.push(Screen {
            name,
            output,
            xdg,
            position: (0, 0),
            logical: (0, 0),
            mode: (0, 0),
            refresh: 0,
            transform: Transform::Normal,
            layer: None,
        });
    }

    pub fn screen(&self, name: u32) -> Option<&Screen> {
        self.screens.iter().find(|screen| screen.name == name)
    }

    pub fn screen_mut(&mut self, name: u32) -> Option<&mut Screen> {
        self.screens.iter_mut().find(|screen| screen.name == name)
    }

    pub fn open<S: Shell>(&mut self, name: u32, namespace: &str, handle: &QueueHandle<S>) {
        let surface = self.compositor.create_surface(handle, ());
        let nothing = self.compositor.create_region(handle, ());
        surface.set_input_region(Some(&nothing));
        nothing.destroy();
        let viewport = self.viewporter.get_viewport(&surface, handle, ());
        let alpha = self.alpha_modifier.get_surface(&surface, handle, ());
        let Some(screen) = self.screens.iter_mut().find(|screen| screen.name == name) else {
            return;
        };
        let role = self.layer_shell.get_layer_surface(
            &surface,
            Some(&screen.output),
            Level::Background,
            namespace.into(),
            handle,
            name,
        );
        role.set_exclusive_zone(-1);
        role.set_keyboard_interactivity(KeyboardInteractivity::None);
        let layer = Layer {
            surface,
            role,
            viewport,
            alpha,
            size: None,
        };
        layer.place(None);
        layer.surface.commit();
        screen.layer = Some(layer);
    }
}

impl<S: Shell> Dispatch<wl_registry::WlRegistry, GlobalListContents, S> for Desk {
    fn event(
        state: &mut S,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        handle: &QueueHandle<S>,
    ) {
        let desk = state.as_mut();
        match event {
            wl_registry::Event::Global {
                name,
                interface,
                version,
            } if interface == WlOutput::interface().name => {
                desk.add_screen(registry, name, version, handle);
            }
            wl_registry::Event::GlobalRemove { name } => {
                let before = desk.screens.len();
                desk.screens.retain(|screen| screen.name != name);
                if desk.screens.len() != before {
                    desk.changes.push(ScreenChange::Removed(name));
                }
            }
            _ => {}
        }
    }
}

impl<S: Shell> Dispatch<WlOutput, u32, S> for Desk {
    fn event(
        state: &mut S,
        _: &WlOutput,
        event: wl_output::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<S>,
    ) {
        let desk = state.as_mut();
        let Some(screen) = desk.screen_mut(*name) else {
            return;
        };
        match event {
            wl_output::Event::Geometry {
                transform: WEnum::Value(transform),
                ..
            } => screen.transform = transform,
            wl_output::Event::Mode {
                flags: WEnum::Value(flags),
                width,
                height,
                refresh,
            } if flags.contains(wl_output::Mode::Current) => {
                screen.mode = (width, height);
                screen.refresh = refresh;
            }
            wl_output::Event::Done => desk.changes.push(ScreenChange::Changed(*name)),
            _ => {}
        }
    }
}

impl<S: Shell> Dispatch<ZxdgOutputV1, u32, S> for Desk {
    fn event(
        state: &mut S,
        _: &ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<S>,
    ) {
        let Some(screen) = state.as_mut().screen_mut(*name) else {
            return;
        };
        match event {
            zxdg_output_v1::Event::LogicalPosition { x, y } => screen.position = (x, y),
            zxdg_output_v1::Event::LogicalSize { width, height } => {
                screen.logical = (width, height)
            }
            _ => {}
        }
    }
}

impl<S: Shell> Dispatch<ZwlrLayerSurfaceV1, u32, S> for Desk {
    fn event(
        state: &mut S,
        role: &ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<S>,
    ) {
        let desk = state.as_mut();
        match event {
            zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                role.ack_configure(serial);
                if let Some(layer) = desk
                    .screen_mut(*name)
                    .and_then(|screen| screen.layer.as_mut())
                {
                    layer.size = Some((width.max(1), height.max(1)));
                    desk.changes.push(ScreenChange::Configured(*name));
                }
            }
            zwlr_layer_surface_v1::Event::Closed => {
                if let Some(screen) = desk.screen_mut(*name) {
                    screen.layer = None;
                }
            }
            _ => {}
        }
    }
}

#[macro_export]
macro_rules! desk_dispatch {
    ($state:ty) => {
        impl AsMut<$crate::Desk> for $state {
            fn as_mut(&mut self) -> &mut $crate::Desk {
                &mut self.desk
            }
        }
        impl $crate::layers::Shell for $state {}
        wayland_client::delegate_dispatch!($state: [wayland_client::protocol::wl_registry::WlRegistry: wayland_client::globals::GlobalListContents] => $crate::Desk);
        wayland_client::delegate_dispatch!($state: [wayland_client::protocol::wl_output::WlOutput: u32] => $crate::Desk);
        wayland_client::delegate_dispatch!($state: [wayland_protocols::xdg::xdg_output::zv1::client::zxdg_output_v1::ZxdgOutputV1: u32] => $crate::Desk);
        wayland_client::delegate_dispatch!($state: [wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1: u32] => $crate::Desk);
        wayland_client::delegate_noop!($state: wayland_client::protocol::wl_compositor::WlCompositor);
        wayland_client::delegate_noop!($state: wayland_client::protocol::wl_subcompositor::WlSubcompositor);
        wayland_client::delegate_noop!($state: wayland_client::protocol::wl_region::WlRegion);
        wayland_client::delegate_noop!($state: ignore wayland_client::protocol::wl_shm::WlShm);
        wayland_client::delegate_noop!($state: ignore wayland_client::protocol::wl_surface::WlSurface);
        wayland_client::delegate_noop!($state: wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter);
        wayland_client::delegate_noop!($state: wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport);
        wayland_client::delegate_noop!($state: wayland_protocols::wp::alpha_modifier::v1::client::wp_alpha_modifier_v1::WpAlphaModifierV1);
        wayland_client::delegate_noop!($state: wayland_protocols::wp::alpha_modifier::v1::client::wp_alpha_modifier_surface_v1::WpAlphaModifierSurfaceV1);
        wayland_client::delegate_noop!($state: wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1::ZwlrLayerShellV1);
        wayland_client::delegate_noop!($state: wayland_protocols::xdg::xdg_output::zv1::client::zxdg_output_manager_v1::ZxdgOutputManagerV1);
    };
}
