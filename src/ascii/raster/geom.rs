use super::braille::braille;
use super::paint::{Painter, draw_glyph};
use crate::ascii::grid::Cell;
use crate::ascii::mode::{Mode, QUAD_CHARS};
use crate::image::Rgba;

pub fn paint_cell(
    p: &mut Painter,
    mode: &Mode,
    cell: &Cell,
    color: bool,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) {
    if cell.ch == ' ' || cell.ch == '\u{3000}' {
        if cell.has_bg && color {
            p.fill_rect(x0, y0, x1, y1, cell.bg);
        }
        return;
    }
    let fg = if color { cell.fg } else { Rgba::WHITE };
    if color && cell.has_bg && mode.kind != "half" {
        p.fill_rect(x0, y0, x1, y1, cell.bg);
    }
    match mode.kind {
        "half" => half(p, cell, fg, color, x0, y0, x1, y1),
        "quad" => quad(p, cell, fg, x0, y0, x1, y1),
        "braille" => {
            let code = cell.ch as u32;
            if (0x2800..=0x28FF).contains(&code) {
                braille(p, (code - 0x2800) as u8, fg, x0, y0, x1, y1);
            } else {
                draw_glyph(p, cell.ch, fg, x0, y0, x1, y1);
            }
        }
        _ => draw_glyph(p, cell.ch, fg, x0, y0, x1, y1),
    }
}

fn half(
    p: &mut Painter,
    cell: &Cell,
    fg: Rgba,
    color: bool,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) {
    if color && cell.has_bg {
        p.fill_rect(x0, y0, x1, y1, cell.bg);
    }
    let ym = y0 + (y1 - y0) / 2;
    match cell.ch {
        '▀' => p.fill_rect(x0, y0, x1, ym, fg),
        '▄' => p.fill_rect(x0, ym, x1, y1, fg),
        '█' => p.fill_rect(x0, y0, x1, y1, fg),
        other => draw_glyph(p, other, fg, x0, y0, x1, y1),
    }
}

fn quad(p: &mut Painter, cell: &Cell, fg: Rgba, x0: usize, y0: usize, x1: usize, y1: usize) {
    let Some(mask) = QUAD_CHARS.iter().position(|&c| c == cell.ch) else {
        draw_glyph(p, cell.ch, fg, x0, y0, x1, y1);
        return;
    };
    let xm = x0 + (x1 - x0) / 2;
    let ym = y0 + (y1 - y0) / 2;
    if mask & 1 != 0 {
        p.fill_rect(x0, y0, xm, ym, fg);
    }
    if mask & 2 != 0 {
        p.fill_rect(xm, y0, x1, ym, fg);
    }
    if mask & 4 != 0 {
        p.fill_rect(x0, ym, xm, y1, fg);
    }
    if mask & 8 != 0 {
        p.fill_rect(xm, ym, x1, y1, fg);
    }
}
