use std::sync::OnceLock;

fn table() -> &'static [[f32; 8]; 8] {
    static T: OnceLock<[[f32; 8]; 8]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [[0f32; 8]; 8];
        for (i, row) in t.iter_mut().enumerate() {
            for (k, cell) in row.iter_mut().enumerate() {
                let c = if k == 0 { (0.5f32).sqrt() } else { 1.0 };
                let ang = ((2 * i + 1) as f32 * k as f32 * std::f32::consts::PI) / 16.0;
                *cell = c * ang.cos();
            }
        }
        t
    })
}

pub fn idct(coef: &[f32; 64]) -> [u8; 64] {
    let t = table();
    let mut tmp = [0f32; 64];
    for v in 0..8 {
        for x in 0..8 {
            let mut s = 0f32;
            for u in 0..8 {
                s += coef[v * 8 + u] * t[x][u];
            }
            tmp[v * 8 + x] = s;
        }
    }
    let mut out = [0u8; 64];
    for y in 0..8 {
        for x in 0..8 {
            let mut s = 0f32;
            for v in 0..8 {
                s += tmp[v * 8 + x] * t[y][v];
            }
            let val = (0.25 * s + 128.0).round();
            out[y * 8 + x] = val.clamp(0.0, 255.0) as u8;
        }
    }
    out
}
