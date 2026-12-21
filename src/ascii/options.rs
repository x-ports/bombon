#[derive(Clone, Debug)]
pub struct Options {
    pub mode: String,
    pub width: usize,
    pub height: usize,
    pub color: bool,
    pub invert: bool,
    pub threshold: i32,
    pub ramp: String,
    pub contrast: bool,
    pub gamma: f64,
    pub clip: f64,
    pub brightness: f64,
    pub saturation: f64,
    pub dither: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            mode: "ascii".into(),
            width: 0,
            height: 0,
            color: false,
            invert: false,
            threshold: 128,
            ramp: String::new(),
            contrast: false,
            gamma: 1.0,
            clip: 0.5,
            brightness: 1.0,
            saturation: 1.0,
            dither: false,
        }
    }
}

impl Options {
    pub fn effective_width(&self) -> usize {
        if self.width < 1 {
            crate::term::terminal_width()
        } else {
            self.width
        }
    }
}
