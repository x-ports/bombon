use crate::image::{Image, Rgba, round_u8};

pub struct Adjust {
    pub brightness: f64,
    pub contrast: f64,
    pub gamma: f64,
    pub saturation: f64,
    pub auto_levels: bool,
    pub clip: f64,
}

impl Default for Adjust {
    fn default() -> Self {
        Self {
            brightness: 1.0,
            contrast: 1.0,
            gamma: 1.0,
            saturation: 1.0,
            auto_levels: false,
            clip: 0.5,
        }
    }
}

pub fn adjust(img: &mut Image, a: &Adjust) {
    if a.contrast != 1.0 {
        let c = a.contrast;
        for p in &mut img.pixels {
            let f = |v: u8| round_u8((v as f64 - 128.0) * c + 128.0);
            *p = Rgba::new(f(p.r), f(p.g), f(p.b), p.a);
        }
    }
    let needs = a.auto_levels || a.gamma != 1.0 || a.brightness != 1.0 || a.saturation != 1.0;
    if needs {
        super::levels::apply_levels(
            img,
            a.auto_levels,
            a.gamma,
            a.clip,
            a.brightness,
            a.saturation,
        );
    }
}
