use super::common::parse_cmd;
use crate::cli::error::{CliError, CmdResult};
use crate::image::codec;
use std::fs;
use std::path::Path;

pub fn run(args: &[String]) -> CmdResult {
    let p = parse_cmd(args, &[], &[])?;
    if p.positionals.len() != 1 {
        return Err(CliError::usage("uso: bombon info <imagen>"));
    }
    let path = Path::new(&p.positionals[0]);
    let data = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let fmt = codec::Format::detect(&data).ok_or("formato de imagen no reconocido")?;
    let img = codec::decode(&data)?;
    println!("{}: {}x{} {}", path.display(), img.width, img.height, fmt.name());
    Ok(())
}
