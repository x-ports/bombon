use crate::image::Rgba;

#[derive(Clone, Copy)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgba,
    pub bg: Rgba,
    pub has_bg: bool,
}

impl Cell {
    pub fn new(ch: char, fg: Rgba) -> Self {
        Self { ch, fg, bg: Rgba::BLACK, has_bg: false }
    }

    pub fn blank() -> Self {
        Self::new(' ', Rgba::BLACK)
    }

    pub fn half(fg: Rgba, bg: Rgba) -> Self {
        Self { ch: '▀', fg, bg, has_bg: true }
    }

    pub fn shaded(ch: char, fg: Rgba, bg: Rgba) -> Self {
        Self { ch, fg, bg, has_bg: true }
    }
}

pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
}

impl Grid {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, cells: vec![Cell::blank(); w * h] }
    }

    pub fn set(&mut self, x: usize, y: usize, c: Cell) {
        self.cells[y * self.w + x] = c;
    }

    pub fn row(&self, y: usize) -> &[Cell] {
        &self.cells[y * self.w..(y + 1) * self.w]
    }
}
