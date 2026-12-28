use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub struct Glyph {
    pub w: usize,
    pub h: usize,
    pub offset: usize,
}

pub struct Atlas {
    pub data: &'static [u8],
    map: HashMap<u32, Glyph>,
}

impl Atlas {
    fn load() -> Self {
        let data: &'static [u8] = include_bytes!("font.bin");
        let mut map = HashMap::new();
        if data.len() >= 8 && &data[0..4] == b"BGF1" {
            let count = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
            let mut pos = 8usize;
            for _ in 0..count {
                if pos + 8 > data.len() {
                    break;
                }
                let cp = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
                let w = u16::from_le_bytes([data[pos + 4], data[pos + 5]]) as usize;
                let h = u16::from_le_bytes([data[pos + 6], data[pos + 7]]) as usize;
                pos += 8;
                let size = w * h;
                if pos + size > data.len() {
                    break;
                }
                map.insert(cp, Glyph { w, h, offset: pos });
                pos += size;
            }
        }
        Self { data, map }
    }

    pub fn glyph(&self, ch: char) -> Option<Glyph> {
        self.map.get(&(ch as u32)).copied()
    }

    pub fn alpha(&self, g: &Glyph, x: usize, y: usize) -> u8 {
        if x >= g.w || y >= g.h {
            return 0;
        }
        self.data[g.offset + y * g.w + x]
    }
}

pub fn atlas() -> &'static Atlas {
    static A: OnceLock<Atlas> = OnceLock::new();
    A.get_or_init(Atlas::load)
}

pub fn coverage(ch: char) -> Option<f64> {
    let a = atlas();
    let g = a.glyph(ch)?;
    let sum: u64 = a.data[g.offset..g.offset + g.w * g.h]
        .iter()
        .map(|&v| v as u64)
        .sum();
    Some(sum as f64 / (g.w * g.h * 255) as f64)
}
