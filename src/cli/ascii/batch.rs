use super::options::AsciiCli;
use crate::ascii::convert::convert;
use crate::ascii::mode::mode_by_name;
use crate::ascii::render::{self, Format, infer_format};
use crate::cli::error::{CliError, CmdResult};
use crate::image::codec;
use std::fs;
use std::path::{Path, PathBuf};

pub fn run(positionals: &[String], cli: AsciiCli) -> CmdResult {
    let (files, dir_input, mut had_error) = super::input::expand(positionals, cli.recursive);
    if files.is_empty() {
        return Err(CliError::usage("no hay imagenes de entrada"));
    }
    let fmt_str = if cli.format.is_empty() {
        match infer_format(&cli.out_path) {
            Format::Html => "html".into(),
            Format::Txt => "txt".into(),
            Format::Png => "png".into(),
            Format::Jpg => "jpg".into(),
            Format::Term => "term".into(),
        }
    } else {
        cli.format.clone()
    };
    let fmt = Format::parse(&fmt_str).map_err(CliError::usage)?;
    if fmt.is_raster() && cli.out_path.is_empty() {
        return Err(CliError::usage("los formatos png/jpg requieren -o <archivo>"));
    }
    let mut o = cli.opts;
    o.color = super::write::resolve_color(cli.force_color, cli.no_color, fmt);
    let mode = mode_by_name(&o.mode);
    let out_path = cli.out_path;
    let out_is_dir = !out_path.is_empty()
        && (dir_input || files.len() > 1 || Path::new(&out_path).is_dir());
    let out_dir = PathBuf::from(&out_path);
    if out_is_dir {
        fs::create_dir_all(&out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    }
    let mut namer = super::naming::Namer::new();
    for file in &files {
        let img = match codec::load(file) {
            Ok(i) => i,
            Err(e) => {
                eprintln!("bombon: {e}");
                had_error = true;
                continue;
            }
        };
        let grid = convert(&img, &o);
        if cli.list_only {
            println!("{}  {}x{}  {}", file.display(), grid.w, grid.h, o.mode);
            continue;
        }
        let target = if out_is_dir {
            namer.target_for(file, &out_dir, fmt)
        } else {
            PathBuf::from(&out_path)
        };
        let title = file
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if out_path.is_empty() {
            let text = render::render(&grid, fmt, o.color, &title);
            if files.len() > 1 {
                eprintln!("\n── {} ──", file.display());
            }
            print!("{text}");
            continue;
        }
        let output = super::write::Output {
            fmt,
            mode: &mode,
            color: o.color,
            target: cli.target,
            cover: cli.cover,
            bg: cli.bg,
            quality: cli.quality,
            title: &title,
        };
        if let Err(e) = super::write::write(&target, &grid, &output) {
            eprintln!("bombon: {e}");
            had_error = true;
            continue;
        }
        eprintln!("escrito: {}", target.display());
    }
    if had_error {
        return Err(CliError::runtime(""));
    }
    Ok(())
}
