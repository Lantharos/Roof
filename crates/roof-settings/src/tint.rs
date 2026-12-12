use std::path::Path;

use adler::Image;

const SAMPLE_SIZE: u32 = 256;
const FLOOR: f32 = 0.2;
const SURFACE: [f32; 3] = [0.086, 0.086, 0.102];
const STRENGTH: f32 = 0.09;

pub(crate) fn of(wallpaper: &Path) -> Option<String> {
    let image = Image::open(wallpaper, SAMPLE_SIZE).ok()?;
    let floor_rows = ((image.height as f32 * FLOOR) as usize).max(1);
    let start = (image.height as usize - floor_rows) * image.width as usize * 4;
    let mut sum = [0.0f32; 4];
    for pixel in image.pixels[start..].as_chunks::<4>().0 {
        for (total, &channel) in sum.iter_mut().zip(pixel) {
            *total += f32::from(channel);
        }
    }
    if sum[3] <= 0.0 {
        return None;
    }
    let average = [sum[0], sum[1], sum[2]].map(|channel| channel / sum[3]);
    let brightest = average.iter().copied().fold(1e-3, f32::max);
    let hue = average.map(|channel| channel / brightest);
    let mean = hue.iter().sum::<f32>() / 3.0;
    let [r, g, b] = [0, 1, 2].map(|index| {
        let channel = SURFACE[index] + (hue[index] - mean) * STRENGTH;
        (channel.clamp(0.0, 1.0) * 255.0).round() as u8
    });
    Some(format!("#{r:02x}{g:02x}{b:02x}"))
}
