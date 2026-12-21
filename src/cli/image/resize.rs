use super::common::run_io;
use crate::cli::error::CmdResult;
use crate::image::ops::resize::{Filter, fit_size, resize};

pub fn run(args: &[String]) -> CmdResult {
    run_io(args, "resize", &["w", "width", "h", "height", "filter"], &[], |img, p| {
        let w = match p.value(&["w", "width"]) {
            Some(_) => Some(p.usize(&["w", "width"], 0)?),
            None => None,
        };
        let h = match p.value(&["h", "height"]) {
            Some(_) => Some(p.usize(&["h", "height"], 0)?),
            None => None,
        };
        if w.is_none() && h.is_none() {
            return Err("resize requiere -w/--width o -h/--height".into());
        }
        let filter = Filter::parse(&p.string(&["filter"], "area"))?;
        let (nw, nh) = fit_size(img.width, img.height, w, h);
        Ok(resize(img, nw, nh, filter))
    })
}
