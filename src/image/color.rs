#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    pub fn luminance(self) -> f64 {
        0.2126 * self.r as f64 + 0.7152 * self.g as f64 + 0.0722 * self.b as f64
    }

    pub fn gray(self) -> Self {
        let l = clamp_u8(self.luminance().round() as i64);
        Self::rgb(l, l, l)
    }

    pub fn invert(self) -> Self {
        Self::new(255 - self.r, 255 - self.g, 255 - self.b, self.a)
    }

    pub fn avg(pixels: &[Rgba]) -> Self {
        if pixels.is_empty() {
            return Self::new(0, 0, 0, 255);
        }
        let (mut r, mut g, mut b, mut a) = (0u64, 0u64, 0u64, 0u64);
        for p in pixels {
            r += p.r as u64;
            g += p.g as u64;
            b += p.b as u64;
            a += p.a as u64;
        }
        let n = pixels.len() as u64;
        Self::new((r / n) as u8, (g / n) as u8, (b / n) as u8, (a / n) as u8)
    }
}

pub fn clamp_u8(v: i64) -> u8 {
    v.clamp(0, 255) as u8
}

pub fn round_u8(v: f64) -> u8 {
    clamp_u8((v + 0.5).floor() as i64)
}
