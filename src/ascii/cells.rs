use super::grid::Cell;
use super::mode::{BRAILLE_BITS, Mode, QUAD_CHARS};
use super::options::Options;
use crate::image::{Image, Rgba};

const BAYER4: [[u8; 4]; 4] = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
];

pub struct Ctx<'a> {
    pub o: &'a Options,
    pub ramp: &'a [char],
    pub thr: f64,
    pub step: f64,
}

pub fn lit(v: f64, o: &Options, thr: f64) -> bool {
    if o.invert { v <= thr } else { v > thr }
}

fn idx(v: f64, x: usize, y: usize, c: &Ctx<'_>) -> usize {
    let mut l = v;
    if c.o.invert {
        l = 255.0 - l;
    }
    if c.o.dither {
        let d = (BAYER4[y & 3][x & 3] as f64 + 0.5) / 16.0;
        l += (d - 0.5) * c.step;
    }
    let i = (l / c.step + 0.5) as i64;
    i.clamp(0, c.ramp.len() as i64 - 1) as usize
}

pub fn make_cell(m: &Mode, img: &Image, x: usize, y: usize, c: &Ctx<'_>) -> Cell {
    match m.kind {
        "half" => half(img, x, y, c),
        "quad" => quad(img, x, y, c),
        "braille" => braille(img, x, y, c),
        _ => {
            let p = img.get(x, y);
            Cell::new(c.ramp[idx(p.luminance(), x, y, c)], p)
        }
    }
}

fn half(img: &Image, x: usize, y: usize, c: &Ctx<'_>) -> Cell {
    let top = img.get(x, 2 * y);
    let bot = img.get(x, 2 * y + 1);
    if c.o.color {
        return Cell::half(top, bot);
    }
    let t = lit(top.luminance(), c.o, c.thr);
    let b = lit(bot.luminance(), c.o, c.thr);
    match (t, b) {
        (true, true) => Cell::new('█', top),
        (true, false) => Cell::new('▀', top),
        (false, true) => Cell::new('▄', bot),
        (false, false) => Cell::blank(),
    }
}

fn quad(img: &Image, x: usize, y: usize, c: &Ctx<'_>) -> Cell {
    let sub = [
        img.get(2 * x, 2 * y),
        img.get(2 * x + 1, 2 * y),
        img.get(2 * x, 2 * y + 1),
        img.get(2 * x + 1, 2 * y + 1),
    ];
    let mut mask = 0usize;
    let mut lit_px: Vec<Rgba> = Vec::new();
    for (i, p) in sub.iter().enumerate() {
        if lit(p.luminance(), c.o, c.thr) {
            mask |= 1 << i;
            lit_px.push(*p);
        }
    }
    let fg = if lit_px.is_empty() { Rgba::avg(&sub) } else { Rgba::avg(&lit_px) };
    Cell::new(QUAD_CHARS[mask], fg)
}

fn braille(img: &Image, x: usize, y: usize, c: &Ctx<'_>) -> Cell {
    let mut bits = 0u8;
    let mut lit_px: Vec<Rgba> = Vec::new();
    for dy in 0..4 {
        for dx in 0..2 {
            let p = img.get(2 * x + dx, 4 * y + dy);
            if lit(p.luminance(), c.o, c.thr) {
                bits |= BRAILLE_BITS[dy][dx];
                lit_px.push(p);
            }
        }
    }
    let ch = char::from_u32(0x2800 + bits as u32).unwrap_or('\u{2800}');
    Cell::new(ch, Rgba::avg(&lit_px))
}
