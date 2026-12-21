use super::common::run_io;
use crate::cli::error::CmdResult;
use crate::image::ops::blur::blur;

pub fn run(args: &[String]) -> CmdResult {
    run_io(args, "blur", &["radius", "r"], &[], |img, p| {
        let r = p.usize(&["radius", "r"], 0)?;
        if r < 1 {
            return Err("blur requiere --radius N (>=1)".into());
        }
        blur(img, r)
    })
}
