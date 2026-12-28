use super::cells::Ctx;
use super::grid::Cell;
use crate::image::{Rgba, round_u8};

const BAYER4: [[u8; 4]; 4] = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
];

fn bayer(x: usize, y: usize) -> f64 {
    (BAYER4[y & 3][x & 3] as f64 + 0.5) / 16.0 - 0.5
}

pub fn idx(v: f64, x: usize, y: usize, c: &Ctx<'_>) -> usize {
    let mut l = v;
    if c.o.invert {
        l = 255.0 - l;
    }
    if c.o.dither {
        l += bayer(x, y) * c.step;
    }
    let i = (l / c.step + 0.5) as i64;
    i.clamp(0, c.ramp.len() as i64 - 1) as usize
}

pub fn ink_idx(v: f64, x: usize, y: usize, c: &Ctx<'_>) -> usize {
    let mut l = v;
    if c.o.invert {
        l = 255.0 - l;
    }
    if c.o.dither {
        l += bayer(x, y) * c.step;
    }
    let max = c.cov.iter().cloned().fold(0.0, f64::max);
    let target = l.clamp(0.0, 255.0) / 255.0 * max;
    let mut best = 0usize;
    let mut best_d = f64::MAX;
    for (i, &cov) in c.cov.iter().enumerate() {
        let d = (cov - target).abs();
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

pub fn lit_at(v: f64, x: usize, y: usize, c: &Ctx<'_>) -> bool {
    let mut vv = v;
    if c.o.dither {
        vv += bayer(x, y) * 128.0;
    }
    if c.o.invert {
        vv <= c.thr
    } else {
        vv > c.thr
    }
}

fn scale(p: Rgba, k: f64) -> Rgba {
    Rgba::rgb(
        round_u8(p.r as f64 * k),
        round_u8(p.g as f64 * k),
        round_u8(p.b as f64 * k),
    )
}

pub fn shade_cell(ch: char, p: Rgba, cov: f64) -> Cell {
    if ch == ' ' || ch == '\u{3000}' || ch == '\u{2800}' || cov <= 0.0 {
        return Cell::shaded(' ', p, p);
    }
    let c = cov.clamp(0.04, 0.9);
    let hi = p.r.max(p.g).max(p.b) as f64;
    let dmax = if hi > 1.0 {
        (255.0 - hi) * c / (hi * (1.0 - c))
    } else {
        0.55
    };
    let d = dmax.clamp(0.20, 0.55);
    let bg = scale(p, 1.0 - d);
    let fg = scale(p, 1.0 - d + d / c);
    Cell::shaded(ch, fg, bg)
}
