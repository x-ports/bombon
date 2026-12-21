use super::common::run_io;
use crate::cli::error::CmdResult;
use crate::image::ops::adjust::{Adjust, adjust};

pub fn run(args: &[String]) -> CmdResult {
    run_io(
        args,
        "adjust",
        &["brightness", "contrast", "gamma", "saturation", "clip"],
        &["auto-levels"],
        |img, p| {
            let a = Adjust {
                brightness: p.f64(&["brightness"], 1.0)?,
                contrast: p.f64(&["contrast"], 1.0)?,
                gamma: p.f64(&["gamma"], 1.0)?,
                saturation: p.f64(&["saturation"], 1.0)?,
                auto_levels: p.flag(&["auto-levels"]),
                clip: p.f64(&["clip"], 0.5)?,
            };
            let mut out = img.clone();
            adjust(&mut out, &a);
            Ok(out)
        },
    )
}
