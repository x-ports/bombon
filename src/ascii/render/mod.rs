pub mod ansi;
pub mod html;
pub mod plain;

use super::grid::Grid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Term,
    Txt,
    Html,
    Png,
    Jpg,
}

impl Format {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "term" | "terminal" => Ok(Self::Term),
            "txt" | "text" => Ok(Self::Txt),
            "html" | "htm" => Ok(Self::Html),
            "png" => Ok(Self::Png),
            "jpg" | "jpeg" => Ok(Self::Jpg),
            other => Err(format!(
                "formato no soportado: {other} (term, txt, html, png, jpg)"
            )),
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Html => ".html",
            Self::Png => ".png",
            Self::Jpg => ".jpg",
            Self::Term | Self::Txt => ".txt",
        }
    }

    pub fn is_raster(self) -> bool {
        matches!(self, Self::Png | Self::Jpg)
    }
}

pub fn infer_format(path: &str) -> Format {
    let lower = path.to_lowercase();
    if lower.ends_with(".html") || lower.ends_with(".htm") {
        Format::Html
    } else if lower.ends_with(".png") {
        Format::Png
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Format::Jpg
    } else if lower.ends_with(".txt") || lower.ends_with(".asc") || lower.ends_with(".ansi") {
        Format::Txt
    } else if !path.is_empty() && !path.ends_with('/') && !std::path::Path::new(path).is_dir() {
        let p = std::path::Path::new(path);
        if p.extension().is_none() {
            return Format::Txt;
        }
        Format::Term
    } else {
        Format::Term
    }
}

pub fn render(grid: &Grid, format: Format, color: bool, title: &str) -> String {
    match format {
        Format::Html => html::render(grid, color, title),
        Format::Term | Format::Txt => {
            if color {
                ansi::render(grid)
            } else {
                plain::render(grid)
            }
        }
        Format::Png | Format::Jpg => String::new(),
    }
}
