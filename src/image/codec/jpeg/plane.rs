pub struct Plane {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}

impl Plane {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, data: vec![0u8; w * h] }
    }

    pub fn get(&self, x: usize, y: usize) -> u8 {
        if self.w == 0 || self.h == 0 {
            return 0;
        }
        let xx = x.min(self.w - 1);
        let yy = y.min(self.h - 1);
        self.data[yy * self.w + xx]
    }
}
