mod adjust;
mod blur;
mod common;
mod convert;
mod crop;
mod flip;
mod info;
mod point;
mod resize;
mod rotate;

use super::error::CmdResult;

pub fn run(cmd: &str, args: &[String]) -> CmdResult {
    if args.iter().any(|a| a == "--help") {
        crate::cli::help::print_cmd(cmd);
        return Ok(());
    }
    match cmd {
        "convert" => convert::run(args),
        "info" => info::run(args),
        "resize" => resize::run(args),
        "crop" => crop::run(args),
        "rotate" => rotate::run(args),
        "flip" => flip::run(args),
        "grayscale" => point::run_gray(args),
        "invert" => point::run_invert(args),
        "adjust" => adjust::run(args),
        "blur" => blur::run(args),
        _ => unreachable!(),
    }
}
