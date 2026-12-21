#[derive(Clone, Copy)]
pub struct Mode {
    pub name: &'static str,
    pub desc: &'static str,
    pub cols: usize,
    pub rows: usize,
    pub kind: &'static str,
    pub ramp: &'static str,
    pub cell_aspect: f64,
}

pub const ASCII_RAMP: &str =
    " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";
const SHORT_RAMP: &str = " .:-=+*#%@";
const SHADE_RAMP: &str = " ░▒▓█";
const CHINESE_RAMP: &str = "\u{3000}·丶丿一乙十人八力口土大女子山工小川己心手文日月中木水火田目石米耳肉自舌舟虫行衣言贝走足车金门雨面食马高鱼鸟龙龘";
const JAPANESE_RAMP: &str = "\u{3000}・、。ぁぃぅぇぉあいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん漢龘";
const NERD_RAMP: &str = " \u{F09DF}\u{F09DE}\u{F0A15}\u{F1A0A}\u{F0246}\u{F1395}\u{F04CE}\u{F0764}\u{F02D8}\u{F02D1}\u{F1853}\u{F0F62}\u{F0638}\u{F0025}";

static MODES: [Mode; 9] = [
    Mode { name: "ascii", desc: "classic 70-level ASCII", cols: 1, rows: 1, kind: "ramp", ramp: ASCII_RAMP, cell_aspect: 0.0 },
    Mode { name: "short", desc: "10-level ASCII (cleaner)", cols: 1, rows: 1, kind: "ramp", ramp: SHORT_RAMP, cell_aspect: 0.0 },
    Mode { name: "shade", desc: "shading blocks ░▒▓█", cols: 1, rows: 1, kind: "ramp", ramp: SHADE_RAMP, cell_aspect: 0.0 },
    Mode { name: "blocks", desc: "half blocks ▀▄█ with real color", cols: 1, rows: 2, kind: "half", ramp: "", cell_aspect: 0.0 },
    Mode { name: "quad", desc: "quadrants ▖▗▘▝ 2x2", cols: 2, rows: 2, kind: "quad", ramp: "", cell_aspect: 0.0 },
    Mode { name: "braille", desc: "braille ⠿ 2x4, highest density", cols: 2, rows: 4, kind: "braille", ramp: "", cell_aspect: 0.0 },
    Mode { name: "chinese", desc: "Chinese characters (Noto Sans CJK)", cols: 1, rows: 1, kind: "ramp", ramp: CHINESE_RAMP, cell_aspect: 1.0 },
    Mode { name: "japanese", desc: "Japanese kana + kanji (Noto Sans CJK)", cols: 1, rows: 1, kind: "ramp", ramp: JAPANESE_RAMP, cell_aspect: 1.0 },
    Mode { name: "nerd", desc: "Nerd Font icons (Hack Nerd Font)", cols: 1, rows: 1, kind: "ramp", ramp: NERD_RAMP, cell_aspect: 0.5 },
];

pub fn modes() -> &'static [Mode] {
    &MODES
}

pub fn mode_by_name(name: &str) -> Mode {
    MODES.iter().find(|m| m.name == name).copied().unwrap_or(MODES[0])
}

impl Mode {
    pub fn aspect(self) -> f64 {
        if self.cell_aspect > 0.0 {
            self.cell_aspect
        } else {
            0.5
        }
    }
}

pub const QUAD_CHARS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

pub const BRAILLE_BITS: [[u8; 2]; 4] = [
    [0x01, 0x08],
    [0x02, 0x10],
    [0x04, 0x20],
    [0x40, 0x80],
];
