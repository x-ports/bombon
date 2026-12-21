use crate::ascii::grid::Grid;
use crate::ascii::mode::Mode;
use crate::ascii::raster::{self, RasterOptions, Target};
use crate::ascii::render::{self, Format};
use crate::image::codec;
use crate::image::Rgba;
use crate::term;
use std::fs;
use std::path::Path;

pub fn resolve_color(force: bool, no: bool, format: Format) -> bool {
    if no {
        return false;
    }
    if force {
        return true;
    }
    match format {
        Format::Html | Format::Png | Format::Jpg => true,
        Format::Txt => false,
        Format::Term => term::stdout_is_tty(),
    }
}

pub struct Output<'a> {
    pub fmt: Format,
    pub mode: &'a Mode,
    pub color: bool,
    pub target: Target,
    pub cover: bool,
    pub bg: Rgba,
    pub quality: u8,
    pub title: &'a str,
}

pub fn write(out: &Path, grid: &Grid, o: &Output<'_>) -> Result<(), String> {
    if o.fmt.is_raster() {
        let opts = RasterOptions {
            color: o.color,
            bg: o.bg,
            target: o.target,
            cover: o.cover,
        };
        let img = raster::render(grid, o.mode, &opts)?;
        codec::save_with_quality(out, &img, o.quality)
    } else {
        let text = render::render(grid, o.fmt, o.color, o.title);
        fs::write(out, text).map_err(|e| format!("{}: {e}", out.display()))
    }
}
