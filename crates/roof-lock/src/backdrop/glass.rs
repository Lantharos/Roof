pub(crate) struct Glass {
    pub(crate) radius: f32,
    pub(crate) shrink: u32,
    pub(crate) brightness: f32,
    pub(crate) saturation: f32,
    pub(crate) wash: Option<([f32; 3], f32)>,
    pub(crate) fluted: bool,
}

const WHITE: [f32; 3] = [250.0 / 255.0, 250.0 / 255.0, 252.0 / 255.0];
const BLACK: [f32; 3] = [8.0 / 255.0, 10.0 / 255.0, 14.0 / 255.0];

const fn glass(radius: f32, shrink: u32, brightness: f32, saturation: f32) -> Glass {
    Glass {
        radius,
        shrink,
        brightness,
        saturation,
        wash: None,
        fluted: false,
    }
}

const fn washed(glass: Glass, color: [f32; 3], alpha: f32) -> Glass {
    Glass {
        wash: Some((color, alpha)),
        ..glass
    }
}

const FLUTED: Glass = Glass {
    fluted: true,
    ..glass(8.0, 1, 1.0, 1.0)
};

pub(crate) fn glass_for(material: &str, dark: bool) -> Glass {
    match (material, dark) {
        ("fluted", _) => FLUTED,
        ("luca", true) => washed(glass(36.0, 2, 0.78, 1.35), WHITE, 0.05),
        ("luca", false) => washed(glass(36.0, 2, 1.02, 1.4), WHITE, 0.22),
        ("maris", true) => washed(glass(300.0, 32, 0.75, 1.25), BLACK, 0.3),
        ("maris", false) => washed(glass(300.0, 32, 1.0, 1.3), WHITE, 0.42),
        ("niko", true) => washed(glass(60.0, 4, 0.62, 0.5), BLACK, 0.12),
        ("niko", false) => washed(glass(60.0, 4, 1.04, 0.55), WHITE, 0.32),
        ("rina", true) => glass(10.0, 1, 0.94, 1.1),
        ("rina", false) => glass(10.0, 1, 1.0, 1.1),
        ("clear", _) => glass(0.0, 1, 1.0, 1.0),
        (_, true) => glass(90.0, 4, 0.65, 1.0),
        (_, false) => washed(glass(90.0, 4, 1.0, 1.5), WHITE, 0.3),
    }
}
