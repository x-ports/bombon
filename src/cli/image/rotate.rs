use super::common::run_io;
use crate::cli::error::CmdResult;
use crate::image::ops::rotate::rotate;

pub fn run(args: &[String]) -> CmdResult {
    run_io(args, "rotate", &["degrees", "angle"], &[], |img, p| {
        let raw = p
            .value(&["degrees", "angle"])
            .ok_or("rotate requiere --degrees 90|180|270")?;
        let deg = raw
            .parse::<i32>()
            .map_err(|_| format!("grados invalidos: {raw}"))?;
        rotate(img, deg)
    })
}
