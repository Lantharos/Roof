use crate::Style;

pub type Size = (f64, f64);
pub type Rect = [f64; 4];

const CENTER: (f64, f64) = (0.5, 0.5);

pub fn cover(content: Size, area: Size, focus: (f64, f64)) -> Rect {
    let scale = (area.0 / content.0).max(area.1 / content.1);
    let (width, height) = (area.0 / scale, area.1 / scale);
    [
        (content.0 - width) * focus.0,
        (content.1 - height) * focus.1,
        width,
        height,
    ]
}

pub fn contain(content: Size, area: Size) -> Size {
    let scale = (area.0 / content.0).min(area.1 / content.1);
    (content.0 * scale, content.1 * scale)
}

pub fn scale_down(content: Size, area: Size) -> Size {
    if content.0 <= area.0 && content.1 <= area.1 {
        content
    } else {
        contain(content, area)
    }
}

pub fn span(content: Size, layout: Rect, screen: Rect) -> Rect {
    let whole = cover(content, (layout[2], layout[3]), CENTER);
    let scale = whole[2] / layout[2];
    [
        whole[0] + (screen[0] - layout[0]) * scale,
        whole[1] + (screen[1] - layout[1]) * scale,
        screen[2] * scale,
        screen[3] * scale,
    ]
}

pub fn bounds(screens: &[Rect]) -> Rect {
    let left = screens.iter().map(|rect| rect[0]).fold(f64::MAX, f64::min);
    let top = screens.iter().map(|rect| rect[1]).fold(f64::MAX, f64::min);
    let right = screens
        .iter()
        .map(|rect| rect[0] + rect[2])
        .fold(f64::MIN, f64::max);
    let bottom = screens
        .iter()
        .map(|rect| rect[1] + rect[3])
        .fold(f64::MIN, f64::max);
    [left, top, right - left, bottom - top]
}

pub fn reduced(content: Size, style: Style, displays: &[Size], layout: Size) -> Option<Size> {
    let largest = |ratio: &dyn Fn(f64, f64) -> f64| {
        displays
            .iter()
            .map(|display| ratio(display.0 / content.0, display.1 / content.1))
            .fold(0.0, f64::max)
    };
    let scale = match style {
        Style::Zoom | Style::Stretched => largest(&f64::max),
        Style::Scaled => largest(&f64::min),
        Style::Spanned => (layout.0 / content.0).max(layout.1 / content.1),
        Style::Hidden | Style::Tiled | Style::Centered => return None,
    };
    (scale < 1.0).then(|| {
        (
            (content.0 * scale).ceil().max(1.0),
            (content.1 * scale).ceil().max(1.0),
        )
    })
}
