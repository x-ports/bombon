use crate::ascii::options::Options;
use crate::ascii::raster::{self, Target};
use crate::cli::args::Parsed;
use crate::cli::error::CliError;
use crate::image::Rgba;
use crate::term;

pub struct AsciiCli {
    pub opts: Options,
    pub out_path: String,
    pub format: String,
    pub force_color: bool,
    pub no_color: bool,
    pub list_only: bool,
    pub recursive: bool,
    pub target: Target,
    pub cover: bool,
    pub bg: Rgba,
    pub quality: u8,
}

pub fn build(p: &Parsed) -> Result<AsciiCli, CliError> {
    let mut o = Options::default();
    o.mode = p.string(&["m", "mode"], "ascii");
    o.width = p.usize(&["w", "width"], 0).map_err(CliError::usage)?;
    o.height = p.usize(&["height"], 0).map_err(CliError::usage)?;
    o.invert = p.flag(&["invert"]);
    o.threshold = match p.value(&["threshold"]) {
        Some(v) => v
            .parse::<i32>()
            .map_err(|_| CliError::usage(format!("threshold invalido: {v}")))?,
        None => 128,
    };
    o.ramp = p.string(&["ramp"], "");
    o.contrast = p.flag(&["contrast"]);
    o.clip = p.f64(&["clip"], 0.5).map_err(CliError::usage)?;
    o.gamma = p.f64(&["gamma"], 1.0).map_err(CliError::usage)?;
    o.brightness = p.f64(&["brightness"], 1.0).map_err(CliError::usage)?;
    o.saturation = p.f64(&["saturation"], 1.0).map_err(CliError::usage)?;
    let no_dither = p.flag(&["no-dither"]);
    o.dither = p.flag(&["dither"]) || (o.mode == "braille" && !no_dither);
    let out_path = p.string(&["o", "out"], "");
    let format = p.string(&["f", "format"], "");
    let mut force_color = p.flag(&["color"]);
    let mut no_color = p.flag(&["no-color"]);
    let recursive = p.flag(&["r", "recursive"]);
    let list_only = p.flag(&["list"]);
    let preset = p.string(&["preset"], "");
    let target = raster::parse_px(&p.string(&["px"], "")).map_err(CliError::usage)?;
    let cover = p.flag(&["cover"]);
    let bg = raster::parse_bg(&p.string(&["bg"], "#000000")).map_err(CliError::usage)?;
    let quality = p.usize(&["quality"], 92).map_err(CliError::usage)?;
    if !(1..=100).contains(&quality) {
        return Err(CliError::usage("quality debe estar entre 1 y 100"));
    }
    let tw = term::terminal_width();
    match preset.as_str() {
        "logo" => {
            if !p.was_set(&["m", "mode"]) { o.mode = "ascii".into(); }
            if !p.was_set(&["w", "width"]) { o.width = 64; }
            if !p.was_set(&["color", "no-color"]) { no_color = true; }
        }
        "wallpaper" => {
            if !p.was_set(&["m", "mode"]) { o.mode = "blocks".into(); }
            if !p.was_set(&["w", "width"]) { o.width = tw; }
            if !p.was_set(&["color", "no-color"]) { force_color = true; }
        }
        "" => {}
        other => {
            return Err(CliError::usage(format!(
                "preset desconocido: {other} (logo o wallpaper)"
            )));
        }
    }
    if o.width < 1 {
        o.width = tw;
    }
    Ok(AsciiCli {
        opts: o,
        out_path,
        format,
        force_color,
        no_color,
        list_only,
        recursive,
        target,
        cover,
        bg,
        quality: quality as u8,
    })
}
