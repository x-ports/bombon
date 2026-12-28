mod braille;
mod geom;
mod glyphs;
mod layout;
mod paint;
mod size;

pub use glyphs::coverage;
pub use size::{Target, parse_px};

use geom::paint_cell;
use layout::{compose, plan};
use paint::Painter;

use crate::ascii::grid::Grid;
use crate::ascii::mode::Mode;
use crate::image::{Image, Rgba};

#[derive(Clone, Copy)]
pub struct RasterOptions {
    pub color: bool,
    pub bg: Rgba,
    pub target: Target,
    pub cover: bool,
}

fn hex_byte(s: &str) -> Result<u8, String> {
    u8::from_str_radix(s, 16).map_err(|_| format!("color invalida: #{s}"))
}

pub fn parse_bg(spec: &str) -> Result<Rgba, String> {
    let t = spec.trim().to_lowercase();
    match t.as_str() {
        "black" => return Ok(Rgba::BLACK),
        "white" => return Ok(Rgba::WHITE),
        "red" => return Ok(Rgba::rgb(255, 0, 0)),
        "green" => return Ok(Rgba::rgb(0, 128, 0)),
        "blue" => return Ok(Rgba::rgb(0, 0, 255)),
        _ => {}
    }
    let hex = t.strip_prefix('#').unwrap_or(&t);
    match hex.len() {
        3 => {
            let r = hex_byte(&hex[0..1])? * 17;
            let g = hex_byte(&hex[1..2])? * 17;
            let b = hex_byte(&hex[2..3])? * 17;
            Ok(Rgba::rgb(r, g, b))
        }
        6 => {
            let r = hex_byte(&hex[0..2])?;
            let g = hex_byte(&hex[2..4])?;
            let b = hex_byte(&hex[4..6])?;
            Ok(Rgba::rgb(r, g, b))
        }
        _ => Err(format!("color de fondo invalida: {spec} (usa #rrggbb, #rgb o nombre)")),
    }
}

pub fn render(grid: &Grid, mode: &Mode, opts: &RasterOptions) -> Result<Image, String> {
    if grid.w == 0 || grid.h == 0 {
        return Err("nada que exportar".into());
    }
    let (cw, ch) = if mode.aspect() >= 0.9 { (32, 32) } else { (16, 32) };
    let lw = grid.w * cw;
    let lh = grid.h * ch;
    let p = plan(lw, lh, opts.target, opts.cover)?;
    if p.rw.saturating_mul(p.rh) > 80_000_000 {
        return Err("imagen de salida demasiado grande".into());
    }
    let mut painter = Painter::new(p.rw, p.rh, opts.bg);
    for y in 0..grid.h {
        let y0 = y * p.rh / grid.h;
        let y1 = (y + 1) * p.rh / grid.h;
        for x in 0..grid.w {
            let x0 = x * p.rw / grid.w;
            let x1 = (x + 1) * p.rw / grid.w;
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let cell = &grid.row(y)[x];
            paint_cell(&mut painter, mode, cell, opts.color, x0, y0, x1, y1);
        }
    }
    Ok(compose(painter.img, p, opts.bg))
}
