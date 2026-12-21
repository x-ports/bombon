use crate::image::Image;

pub struct Planes {
    pub pw: usize,
    y: Vec<u8>,
    cb: Vec<u8>,
    cr: Vec<u8>,
}

fn to_ycbcr(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let (r, g, b) = (r as f64, g as f64, b as f64);
    let y = 0.299 * r + 0.587 * g + 0.114 * b;
    let cb = 128.0 - 0.168_736 * r - 0.331_264 * g + 0.5 * b;
    let cr = 128.0 + 0.5 * r - 0.418_688 * g - 0.081_312 * b;
    let clamp = |v: f64| v.round().clamp(0.0, 255.0) as u8;
    (clamp(y), clamp(cb), clamp(cr))
}

fn pad(plane: &mut [u8], w: usize, h: usize, pw: usize, ph: usize) {
    for y in 0..h {
        let last = plane[y * pw + w - 1];
        for x in w..pw {
            plane[y * pw + x] = last;
        }
    }
    for y in h..ph {
        let src = (h - 1) * pw;
        let dst = y * pw;
        for x in 0..pw {
            plane[dst + x] = plane[src + x];
        }
    }
}

impl Planes {
    pub fn from_image(img: &Image) -> Self {
        let pw = img.width.div_ceil(8) * 8;
        let ph = img.height.div_ceil(8) * 8;
        let mut y = vec![0u8; pw * ph];
        let mut cb = vec![0u8; pw * ph];
        let mut cr = vec![0u8; pw * ph];
        for py in 0..img.height {
            for px in 0..img.width {
                let p = img.get(px, py);
                let (yy, cbb, crr) = to_ycbcr(p.r, p.g, p.b);
                let idx = py * pw + px;
                y[idx] = yy;
                cb[idx] = cbb;
                cr[idx] = crr;
            }
        }
        pad(&mut y, img.width, img.height, pw, ph);
        pad(&mut cb, img.width, img.height, pw, ph);
        pad(&mut cr, img.width, img.height, pw, ph);
        Self { pw, y, cb, cr }
    }

    fn plane(&self, comp: usize) -> &[u8] {
        match comp {
            0 => &self.y,
            1 => &self.cb,
            _ => &self.cr,
        }
    }

    pub fn block(&self, comp: usize, x: usize, y: usize) -> [f32; 64] {
        let plane = self.plane(comp);
        let mut out = [0f32; 64];
        for dy in 0..8 {
            for dx in 0..8 {
                out[dy * 8 + dx] = plane[(y + dy) * self.pw + x + dx] as f32 - 128.0;
            }
        }
        out
    }
}
