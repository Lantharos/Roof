use gstreamer_video::{VideoChromaSite, VideoColorMatrix, VideoColorRange, VideoInfo};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::wp::color_representation::v1::client::{
    wp_color_representation_manager_v1::WpColorRepresentationManagerV1,
    wp_color_representation_surface_v1::{
        ChromaLocation, Coefficients, Range, WpColorRepresentationSurfaceV1,
    },
};

use crate::Live;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Color {
    coefficients: Coefficients,
    range: Range,
    chroma: ChromaLocation,
}

impl Color {
    pub(crate) fn of(info: &VideoInfo) -> Self {
        let colorimetry = info.colorimetry();
        let site = info.chroma_site();
        Self {
            coefficients: match colorimetry.matrix() {
                VideoColorMatrix::Bt601 | VideoColorMatrix::Fcc => Coefficients::Bt601,
                VideoColorMatrix::Bt2020 => Coefficients::Bt2020,
                _ => Coefficients::Bt709,
            },
            range: if colorimetry.range() == VideoColorRange::Range0_255 {
                Range::Full
            } else {
                Range::Limited
            },
            chroma: if site.contains(VideoChromaSite::COSITED) {
                ChromaLocation::Type2
            } else if site.contains(VideoChromaSite::V_COSITED) {
                ChromaLocation::Type3
            } else if site.contains(VideoChromaSite::NONE) {
                ChromaLocation::Type1
            } else {
                ChromaLocation::Type0
            },
        }
    }
}

pub(crate) struct Stated {
    surface: WpColorRepresentationSurfaceV1,
    color: Option<Color>,
}

impl Stated {
    pub(crate) fn new(live: &Live, surface: &WlSurface) -> Self {
        Self {
            surface: live.colors.get_surface(surface, &live.handle, ()),
            color: None,
        }
    }

    pub(crate) fn follow(&mut self, color: Color) {
        if self.color.replace(color) != Some(color) {
            self.surface
                .set_coefficients_and_range(color.coefficients, color.range);
            self.surface.set_chroma_location(color.chroma);
        }
    }
}

impl Drop for Stated {
    fn drop(&mut self) {
        self.surface.destroy();
    }
}

wayland_client::delegate_noop!(Live: ignore WpColorRepresentationManagerV1);
wayland_client::delegate_noop!(Live: WpColorRepresentationSurfaceV1);
