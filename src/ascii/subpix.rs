use super::cells::Ctx;
use super::grid::Cell;
use super::ink::{lit_at, shade_cell};
use super::mode::{BRAILLE_BITS, QUAD_CHARS};
use crate::image::{Image, Rgba};

pub fn half(img: &Image, x: usize, y: usize, c: &Ctx<'_>) -> Cell {
    let top = img.get(x, 2 * y);
    let bot = img.get(x, 2 * y + 1);
    if c.o.color {
        return Cell::half(top, bot);
    }
    let t = lit_at(top.luminance(), x, 2 * y, c);
    let b = lit_at(bot.luminance(), x, 2 * y + 1, c);
    match (t, b) {
        (true, true) => Cell::new('█', top),
        (true, false) => Cell::new('▀', top),
        (false, true) => Cell::new('▄', bot),
        (false, false) => Cell::blank(),
    }
}

pub fn quad(img: &Image, x: usize, y: usize, c: &Ctx<'_>) -> Cell {
    let sub = [
        img.get(2 * x, 2 * y),
        img.get(2 * x + 1, 2 * y),
        img.get(2 * x, 2 * y + 1),
        img.get(2 * x + 1, 2 * y + 1),
    ];
    let mut mask = 0usize;
    let mut lit_px: Vec<Rgba> = Vec::new();
    let mut dark_px: Vec<Rgba> = Vec::new();
    for (i, p) in sub.iter().enumerate() {
        if lit_at(p.luminance(), 2 * x + i % 2, 2 * y + i / 2, c) {
            mask |= 1 << i;
            lit_px.push(*p);
        } else {
            dark_px.push(*p);
        }
    }
    let fg = if lit_px.is_empty() { Rgba::avg(&sub) } else { Rgba::avg(&lit_px) };
    if c.o.color {
        let bg = if dark_px.is_empty() { fg } else { Rgba::avg(&dark_px) };
        if mask == 0 {
            return Cell::shaded(' ', fg, bg);
        }
        return Cell::shaded(QUAD_CHARS[mask], fg, bg);
    }
    Cell::new(QUAD_CHARS[mask], fg)
}

pub fn braille(img: &Image, x: usize, y: usize, c: &Ctx<'_>) -> Cell {
    let mut bits = 0u8;
    let mut all_px: Vec<Rgba> = Vec::with_capacity(8);
    let mut lit_px: Vec<Rgba> = Vec::with_capacity(8);
    for dy in 0..4 {
        for dx in 0..2 {
            let p = img.get(2 * x + dx, 4 * y + dy);
            all_px.push(p);
            if lit_at(p.luminance(), 2 * x + dx, 4 * y + dy, c) {
                bits |= BRAILLE_BITS[dy][dx];
                lit_px.push(p);
            }
        }
    }
    let ch = char::from_u32(0x2800 + bits as u32).unwrap_or('\u{2800}');
    if c.o.color {
        let avg = Rgba::avg(&all_px);
        let cov = lit_px.len() as f64 / 8.0 * 0.5;
        return shade_cell(ch, avg, cov);
    }
    Cell::new(ch, Rgba::avg(&lit_px))
}
