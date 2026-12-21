use crate::ascii::render::Format;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub struct Namer {
    used: HashSet<String>,
}

impl Namer {
    pub fn new() -> Self {
        Self { used: HashSet::new() }
    }

    pub fn target_for(&mut self, file: &Path, out_dir: &Path, fmt: Format) -> PathBuf {
        let base = file
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "out".into());
        let ext = fmt.extension();
        let mut name = format!("{base}{ext}");
        let mut n = 2usize;
        while self.used.contains(&name.to_lowercase()) {
            name = format!("{base}-{n}{ext}");
            n += 1;
        }
        self.used.insert(name.to_lowercase());
        out_dir.join(name)
    }
}
