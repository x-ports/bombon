use super::common::{io_pair, parse_cmd};
use crate::cli::error::CmdResult;
use crate::image::codec;

pub fn run(args: &[String]) -> CmdResult {
    let p = parse_cmd(args, &[], &[])?;
    let (inp, out) = io_pair(&p, "convert")?;
    let img = codec::load(&inp)?;
    codec::save(&out, &img)?;
    eprintln!("escrito: {}", out.display());
    Ok(())
}
