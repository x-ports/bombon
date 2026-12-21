mod batch;
mod input;
mod naming;
mod options;

use crate::cli::args::Spec;
use crate::cli::error::{CmdResult, parse_args};
use crate::cli::help;

const VALUES: &[&str] = &[
    "m", "mode", "w", "width", "height", "o", "out", "f", "format", "threshold", "ramp",
    "clip", "gamma", "brightness", "saturation", "preset",
];
const FLAGS: &[&str] = &[
    "color", "no-color", "invert", "contrast", "dither", "r", "recursive", "list", "h", "help",
];

pub fn run(args: &[String]) -> CmdResult {
    let p = parse_args(args, &Spec { values: VALUES, flags: FLAGS })?;
    if p.flag(&["h", "help"]) {
        help::print_help();
        return Ok(());
    }
    let cli = options::build(&p)?;
    batch::run(&p.positionals, cli)
}
