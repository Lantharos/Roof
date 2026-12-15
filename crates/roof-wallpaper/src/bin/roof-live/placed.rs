use roof_settings::Snapshot;
use roof_wallpaper::{Layer, Mode, Style, fit};

use crate::frames::Frame;

pub(crate) fn place(layer: &Layer, frame: &Frame, size: (u32, u32), snapshot: &Snapshot) {
    let content = (f64::from(frame.size.0), f64::from(frame.size.1));
    let area = (f64::from(size.0), f64::from(size.1));
    let whole = [0.0, 0.0, content.0, content.1];
    let (fitted, source) = match Style::current(snapshot) {
        Style::Stretched => (None, whole),
        Style::Scaled => (Some(fit::contain(content, area)), whole),
        Style::Centered => (Some(fit::scale_down(content, area)), whole),
        _ => {
            let focus = Mode::current(snapshot).focus(snapshot);
            (None, fit::cover(content, area, focus))
        }
    };
    layer.place(fitted.map(|(width, height)| (width.round() as u32, height.round() as u32)));
    let destination = match fitted {
        Some((width, height)) => (width.round() as i32, height.round() as i32),
        None => (size.0 as i32, size.1 as i32),
    };
    let [x, y, width, height] = source;
    layer.viewport.set_source(x, y, width, height);
    layer
        .viewport
        .set_destination(destination.0.max(1), destination.1.max(1));
}
