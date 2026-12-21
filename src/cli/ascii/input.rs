use std::fs;
use std::path::{Path, PathBuf};

pub fn is_image(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "ppm" | "pgm" | "pbm" | "pam" | "pnm"
    )
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            walk(&path, out)?;
        } else if is_image(&path) {
            out.push(path);
        }
    }
    Ok(())
}

pub fn list_images(dir: &Path, recursive: bool) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    if recursive {
        walk(dir, &mut out).map_err(|e| format!("{}: {e}", dir.display()))?;
    } else {
        let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_image(&path) {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

pub fn expand(args: &[String], recursive: bool) -> (Vec<PathBuf>, bool, bool) {
    let mut files = Vec::new();
    let mut dir_input = false;
    let mut had_error = false;
    for arg in args {
        let path = Path::new(arg);
        let meta = match fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("bombon: {arg}: {e}");
                had_error = true;
                continue;
            }
        };
        if meta.is_dir() {
            dir_input = true;
            match list_images(path, recursive) {
                Ok(found) => files.extend(found),
                Err(e) => {
                    eprintln!("bombon: {e}");
                    had_error = true;
                }
            }
        } else {
            files.push(path.to_path_buf());
        }
    }
    (files, dir_input, had_error)
}
