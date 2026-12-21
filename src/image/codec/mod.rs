pub mod bmp;
pub mod checksum;
pub mod deflate;
pub mod gif;
pub mod jpeg;
pub mod png;
pub mod pnm;

use crate::image::Image;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Bmp,
    Jpeg,
    Gif,
    Pnm,
}

impl Format {
    pub fn name(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Bmp => "bmp",
            Self::Jpeg => "jpeg",
            Self::Gif => "gif",
            Self::Pnm => "pnm",
        }
    }

    pub fn detect(data: &[u8]) -> Option<Self> {
        if data.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) {
            Some(Self::Png)
        } else if data.starts_with(b"BM") {
            Some(Self::Bmp)
        } else if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
            Some(Self::Gif)
        } else if data.len() > 1 && data[0] == b'P' && (b'1'..=b'7').contains(&data[1]) {
            Some(Self::Pnm)
        } else {
            None
        }
    }

    pub fn from_extension(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_lowercase();
        match ext.as_str() {
            "png" => Some(Self::Png),
            "bmp" => Some(Self::Bmp),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "gif" => Some(Self::Gif),
            "ppm" | "pgm" | "pbm" | "pam" | "pnm" => Some(Self::Pnm),
            _ => None,
        }
    }
}

pub fn decode(data: &[u8]) -> Result<Image, String> {
    let fmt = Format::detect(data).ok_or("formato de imagen no reconocido")?;
    match fmt {
        Format::Png => png::decode(data),
        Format::Bmp => bmp::decode(data),
        Format::Jpeg => jpeg::decode(data),
        Format::Gif => gif::decode(data),
        Format::Pnm => pnm::decode(data),
    }
}

pub fn load(path: &Path) -> Result<Image, String> {
    let data = fs::read(path).map_err(|e| format!("no se pudo leer {}: {e}", path.display()))?;
    decode(&data).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn save(path: &Path, img: &Image) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let bytes = match ext.as_str() {
        "png" => png::encode(img),
        "bmp" => bmp::encode(img),
        "ppm" => pnm::encode_ppm(img),
        "pgm" => pnm::encode_pgm(img),
        "pam" => pnm::encode_pam(img),
        "jpg" | "jpeg" | "gif" => {
            return Err(format!(
                "bombon no codifica .{ext} (solo decodifica); usa .png, .bmp, .ppm, .pgm o .pam"
            ));
        }
        _ => return Err(format!("extension de salida no soportada: .{ext}")),
    };
    fs::write(path, bytes).map_err(|e| format!("no se pudo escribir {}: {e}", path.display()))
}
