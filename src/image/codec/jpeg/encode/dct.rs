use std::sync::OnceLock;

fn basis() -> &'static [[f32; 8]; 8] {
    static T: OnceLock<[[f32; 8]; 8]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [[0f32; 8]; 8];
        for (k, row) in t.iter_mut().enumerate() {
            for (n, cell) in row.iter_mut().enumerate() {
                let c = if k == 0 { (0.5f32).sqrt() } else { 1.0 };
                let ang = ((2 * n + 1) as f32 * k as f32 * std::f32::consts::PI) / 16.0;
                *cell = 0.5 * c * ang.cos();
            }
        }
        t
    })
}

pub fn fdct(block: &[f32; 64]) -> [f32; 64] {
    let t = basis();
    let mut tmp = [0f32; 64];
    for y in 0..8 {
        for u in 0..8 {
            let mut s = 0f32;
            for x in 0..8 {
                s += block[y * 8 + x] * t[u][x];
            }
            tmp[y * 8 + u] = s;
        }
    }
    let mut out = [0f32; 64];
    for v in 0..8 {
        for u in 0..8 {
            let mut s = 0f32;
            for y in 0..8 {
                s += tmp[y * 8 + u] * t[v][y];
            }
            out[v * 8 + u] = s;
        }
    }
    out
}
