use crate::image::{Image, Rgba, round_u8};

pub fn apply_levels(
    img: &mut Image,
    auto: bool,
    gamma: f64,
    clip: f64,
    brightness: f64,
    saturation: f64,
) {
    let gamma = if gamma <= 0.0 { 1.0 } else { gamma };
    let brightness = if brightness <= 0.0 { 1.0 } else { brightness };
    let saturation = if saturation <= 0.0 { 1.0 } else { saturation };
    let clip = clip.clamp(0.0, 10.0);
    let (mut lo, mut hi) = (0i32, 255i32);
    if auto {
        let mut hist = [0u64; 256];
        let mut total = 0u64;
        for p in &img.pixels {
            let l = (0.2126 * p.r as f64 + 0.7152 * p.g as f64 + 0.0722 * p.b as f64) as i64;
            hist[l.clamp(0, 255) as usize] += 1;
            total += 1;
        }
        if total == 0 {
            return;
        }
        let cut = (total as f64 * clip / 100.0) as u64;
        let mut acc = 0u64;
        for (i, &c) in hist.iter().enumerate() {
            acc += c;
            if acc > cut {
                lo = i as i32;
                break;
            }
        }
        acc = 0;
        for (i, &c) in hist.iter().enumerate().rev() {
            acc += c;
            if acc > cut {
                hi = i as i32;
                break;
            }
        }
        if hi <= lo {
            hi = lo + 1;
        }
    }
    let mut lut = [0f64; 256];
    let inv = 1.0 / gamma;
    let span = (hi - lo) as f64;
    for (i, slot) in lut.iter_mut().enumerate() {
        let mut v = ((i as i32 - lo) as f64 / span * 255.0).clamp(0.0, 255.0);
        if gamma != 1.0 {
            v = 255.0 * (v / 255.0).powf(inv);
        }
        *slot = (v * brightness).min(255.0);
    }
    for p in &mut img.pixels {
        let (r, g, b) = (p.r as f64, p.g as f64, p.b as f64);
        let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let gain = if l > 0.5 {
            lut[((l + 0.5) as usize).min(255)] / l
        } else {
            0.0
        };
        let (mut nr, mut ng, mut nb) = (r * gain, g * gain, b * gain);
        if saturation != 1.0 {
            let nl = 0.2126 * nr + 0.7152 * ng + 0.0722 * nb;
            nr = nl + (nr - nl) * saturation;
            ng = nl + (ng - nl) * saturation;
            nb = nl + (nb - nl) * saturation;
        }
        *p = Rgba::new(round_u8(nr), round_u8(ng), round_u8(nb), p.a);
    }
}
