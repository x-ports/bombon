use super::common::run_io;
use crate::cli::error::CmdResult;
use crate::image::ops::crop::crop;

pub fn run(args: &[String]) -> CmdResult {
    run_io(args, "crop", &["x", "y", "width", "height", "w", "h"], &[], |img, p| {
        let x = p.usize(&["x"], 0)?;
        let y = p.usize(&["y"], 0)?;
        let w = p.usize(&["width", "w"], 0)?;
        let h = p.usize(&["height", "h"], 0)?;
        if w == 0 || h == 0 {
            return Err("crop requiere --width y --height positivos".into());
        }
        crop(img, x, y, w, h)
    })
}
