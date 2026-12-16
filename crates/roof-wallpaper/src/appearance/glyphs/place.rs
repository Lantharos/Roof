use super::mask::Mask;

pub(super) fn place(mask: &Mask, glyph_box: f32, size: usize) -> Vec<u8> {
    let bounds = &mask.bounds;
    let scale = glyph_box / bounds.width.max(bounds.height) as f32;
    let offset_x = (size as f32 - bounds.width as f32 * scale) / 2.0;
    let offset_y = (size as f32 - bounds.height as f32 * scale) / 2.0;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let (coverage, ink) = footprint(
                mask,
                (x as f32 - offset_x) / scale,
                (y as f32 - offset_y) / scale,
                1.0 / scale,
            );
            if coverage <= 0.0 {
                continue;
            }
            let grey = (ink / coverage * 255.0).round().clamp(0.0, 255.0) as u8;
            let at = (y * size + x) * 4;
            rgba[at..at + 4].copy_from_slice(&[grey, grey, grey, (coverage * 255.0).round() as u8]);
        }
    }
    rgba
}

fn footprint(mask: &Mask, left: f32, top: f32, span: f32) -> (f32, f32) {
    let bounds = &mask.bounds;
    let first = |start: f32| start.floor().max(0.0) as usize;
    let last = |start: f32, limit: usize| ((start + span).ceil() as usize).min(limit);
    let (x0, x1) = (first(left), last(left, bounds.width));
    let (y0, y1) = (first(top), last(top, bounds.height));
    let (mut coverage, mut ink, mut area) = (0.0, 0.0, 0.0);
    for y in y0..y1 {
        let height = overlap(y as f32, top, span);
        for x in x0..x1 {
            let weight = overlap(x as f32, left, span) * height;
            let index = (bounds.top + y) * mask.width + bounds.left + x;
            coverage += mask.coverage[index] * weight;
            ink += mask.coverage[index] * mask.level[index] * weight;
            area += weight;
        }
    }
    let whole = span * span;
    if area <= 0.0 {
        return (0.0, 0.0);
    }
    (coverage / whole.max(area), ink / whole.max(area))
}

fn overlap(cell: f32, start: f32, span: f32) -> f32 {
    ((cell + 1.0).min(start + span) - cell.max(start)).max(0.0)
}
