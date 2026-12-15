use std::fs::File;
use std::io::BufReader;

use serde_json::{Value, json};

const REACH: i64 = 5;

pub(crate) struct Screenshot {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    displays: Vec<Display>,
}

struct Display {
    name: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

impl Screenshot {
    pub(crate) fn load(path: &str, layout: &str) -> Option<Self> {
        let decoder = png::Decoder::new(BufReader::new(File::open(path).ok()?));
        let mut reader = decoder.read_info().ok()?;
        let mut rgba = vec![0; reader.output_buffer_size()?];
        let frame = reader.next_frame(&mut rgba).ok()?;
        if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
            return None;
        }
        Some(Self {
            width: frame.width,
            height: frame.height,
            rgba,
            displays: layout.lines().filter_map(display).collect(),
        })
    }

    pub(crate) fn look(&self, at: &Value) -> Option<Value> {
        let (x, y) = self.pixel(at)?;
        let grid: Vec<String> = (-REACH..=REACH)
            .flat_map(|row| (-REACH..=REACH).map(move |column| (x + column, y + row)))
            .map(|(x, y)| hex(self.color(x, y)))
            .collect();
        Some(json!({ "grid": grid, "color": hex(self.color(x, y)) }))
    }

    pub(crate) fn pick(&self, at: &Value) -> Option<Value> {
        let (x, y) = self.pixel(at)?;
        let [red, green, blue] = self.color(x, y);
        let share = |channel: u8| f64::from(channel) / f64::from(u8::MAX);
        Some(json!({ "color": [share(red), share(green), share(blue)] }))
    }

    fn pixel(&self, at: &Value) -> Option<(i64, i64)> {
        let name = at["output"].as_str()?;
        let display = self.displays.iter().find(|display| display.name == name)?;
        let along = |key: &str, size: &str, start: u32, pixels: u32| {
            let share = at[key].as_f64()? / at[size].as_f64().filter(|size| *size > 0.0)?;
            Some(i64::from(start) + (share * f64::from(pixels)).floor() as i64)
        };
        Some((
            along("x", "width", display.x, display.width)?,
            along("y", "height", display.y, display.height)?,
        ))
    }

    fn color(&self, x: i64, y: i64) -> [u8; 3] {
        let x = x.clamp(0, i64::from(self.width) - 1) as usize;
        let y = y.clamp(0, i64::from(self.height) - 1) as usize;
        let index = (y * self.width as usize + x) * 4;
        [self.rgba[index], self.rgba[index + 1], self.rgba[index + 2]]
    }
}

fn display(line: &str) -> Option<Display> {
    let mut words = line.split_whitespace();
    let name = words.next()?.to_owned();
    let mut number = || words.next()?.parse().ok();
    Some(Display {
        name,
        x: number()?,
        y: number()?,
        width: number()?,
        height: number()?,
    })
}

fn hex([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}
