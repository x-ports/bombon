use crate::cli::args::{Parsed, Spec};
use crate::cli::error::{CliError, CmdResult, parse_args};
use crate::image::Image;
use crate::image::codec;
use std::path::PathBuf;

pub fn parse_cmd(args: &[String], values: &[&str], flags: &[&str]) -> CmdResult<Parsed> {
    parse_args(args, &Spec { values, flags })
}

pub fn io_pair(p: &Parsed, cmd: &str) -> CmdResult<(PathBuf, PathBuf)> {
    if p.positionals.len() != 2 {
        return Err(CliError::usage(format!(
            "uso: bombon {cmd} <entrada> <salida> [opciones]"
        )));
    }
    Ok((PathBuf::from(&p.positionals[0]), PathBuf::from(&p.positionals[1])))
}

pub fn run_io(
    args: &[String],
    cmd: &str,
    values: &[&str],
    flags: &[&str],
    f: impl FnOnce(&Image, &Parsed) -> Result<Image, String>,
) -> CmdResult {
    let p = parse_cmd(args, values, flags)?;
    let (inp, out) = io_pair(&p, cmd)?;
    let img = codec::load(&inp)?;
    let result = f(&img, &p)?;
    codec::save(&out, &result)?;
    eprintln!("escrito: {}", out.display());
    Ok(())
}
