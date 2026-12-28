pub mod args;
pub mod ascii;
pub mod error;
pub mod help;
mod help_cmds;
pub mod image;

use error::{CliError, CmdResult};

pub fn run(args: &[String]) -> i32 {
    match dispatch(args) {
        Ok(()) => 0,
        Err(e) => {
            if !e.msg.is_empty() {
                eprintln!("bombon: {}", e.msg);
            }
            e.code
        }
    }
}

fn dispatch(args: &[String]) -> CmdResult {
    if args.is_empty() {
        help::print_help();
        return Ok(());
    }
    match args[0].as_str() {
        "ascii" | "a" => ascii::run(&args[1..]),
        "modes" | "--modes" => {
            help::print_modes();
            Ok(())
        }
        "convert" | "info" | "resize" | "crop" | "rotate" | "flip" | "grayscale" | "invert"
        | "adjust" | "blur" => image::run(&args[0], &args[1..]),
        "help" | "-h" | "--help" => {
            match args.get(1) {
                Some(cmd) => help::print_cmd(cmd),
                None => help::print_help(),
            }
            Ok(())
        }
        "version" | "-V" | "--version" => {
            println!("bombon {}", help::VERSION);
            Ok(())
        }
        other => {
            let p = std::path::Path::new(other);
            if other.starts_with('-') || p.exists() || p.extension().is_some() {
                ascii::run(args)
            } else {
                Err(CliError::usage(format!(
                    "comando desconocido: {other} (usa bombon help)"
                )))
            }
        }
    }
}
