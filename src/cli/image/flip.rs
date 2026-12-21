use super::common::run_io;
use crate::cli::error::CmdResult;
use crate::image::ops::flip::flip;

pub fn run(args: &[String]) -> CmdResult {
    run_io(args, "flip", &[], &["horizontal", "vertical"], |img, p| {
        let h = p.flag(&["horizontal"]);
        let v = p.flag(&["vertical"]);
        if !h && !v {
            return Err("flip requiere --horizontal o --vertical".into());
        }
        Ok(flip(img, h, v))
    })
}
