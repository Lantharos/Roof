use super::color::{Rgb, to_oklch};

const BLOCK: usize = 3;

pub(crate) fn wallpaper_chroma(samples: &[Rgb], grid: usize) -> f64 {
    let blocks = if samples.is_empty() { 0 } else { grid / BLOCK };
    if blocks == 0 {
        return 0.0;
    }
    let block_chroma = |row: usize, column: usize| {
        let mut mean = [0.0f64; 3];
        for y in row * BLOCK..(row + 1) * BLOCK {
            for x in column * BLOCK..(column + 1) * BLOCK {
                for (sum, channel) in mean.iter_mut().zip(samples[y * grid + x]) {
                    *sum += f64::from(channel) / (BLOCK * BLOCK) as f64;
                }
            }
        }
        to_oklch(mean.map(|channel| channel.round() as u8))[1]
    };
    let total: f64 = (0..blocks)
        .flat_map(|row| (0..blocks).map(move |column| (row, column)))
        .map(|(row, column)| block_chroma(row, column))
        .sum();
    total / (blocks * blocks) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grey_has_no_chroma() {
        assert!(wallpaper_chroma(&[[128, 128, 128]; 36], 6) < 1e-6);
    }

    #[test]
    fn checkered_colours_average_out_within_a_block() {
        let checkered: Vec<Rgb> = (0..36)
            .map(|index| {
                if index % 2 == 0 {
                    [255, 0, 0]
                } else {
                    [0, 255, 255]
                }
            })
            .collect();
        let solid = wallpaper_chroma(&[[255, 0, 0]; 36], 6);
        assert!(wallpaper_chroma(&checkered, 6) < solid / 2.0);
    }
}
