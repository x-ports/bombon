use crate::image::Image;
use crate::image::codec::{jpeg, png};
use super::{bmp, pnm};

pub fn save(path: &std::path::Path, img: &Image) -> Result<(), String> {
    save_with_quality(path, img, 92)
}

pub fn save_with_quality(path: &std::path::Path, img: &Image, quality: u8) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let bytes = match ext.as_str() {
        "png" => png::encode(img),
        "jpg" | "jpeg" => jpeg::encode(img, quality)?,
        "bmp" => bmp::encode(img),
        "ppm" => pnm::encode_ppm(img),
        "pgm" => pnm::encode_pgm(img),
        "pam" => pnm::encode_pam(img),
        "gif" => {
            return Err("bombon no codifica .gif (solo decodifica); usa .png, .jpg, .bmp, .ppm, .pgm o .pam".into());
        }
        _ => return Err(format!("extension de salida no soportada: .{ext}")),
    };
    std::fs::write(path, bytes).map_err(|e| format!("no se pudo escribir {}: {e}", path.display()))
}
