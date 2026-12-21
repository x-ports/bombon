use super::bits::Bits;
use super::block::{decode_block, write_block};
use super::color::compose;
use super::plane::Plane;
use super::state::{Frame, ScanInfo, State};
use crate::image::Image;

fn table<'a, T>(v: &'a [Option<T>], idx: usize, what: &str) -> Result<&'a T, String> {
    v.get(idx)
        .and_then(|o| o.as_ref())
        .ok_or_else(|| format!("falta tabla JPEG {what} {idx}"))
}

pub fn decode_scan(state: &State, entropy: &[u8]) -> Result<Image, String> {
    let frame = state.frame.as_ref().ok_or("JPEG sin SOF")?;
    let scan = state.scan.as_ref().ok_or("JPEG sin SOS")?;
    if frame.comps.len() == 1 {
        return decode_single(state, frame, scan, entropy);
    }
    if scan.comps.len() != frame.comps.len() {
        return Err("escaneo JPEG no entrelazado no soportado".into());
    }
    let mut seen = vec![false; frame.comps.len()];
    for sc in &scan.comps {
        if sc.comp >= frame.comps.len() || seen[sc.comp] {
            return Err("escaneo JPEG invalido".into());
        }
        seen[sc.comp] = true;
    }
    let mcu_cols = frame.width.div_ceil(frame.max_h * 8);
    let mcu_rows = frame.height.div_ceil(frame.max_v * 8);
    let mut planes: Vec<Plane> = (0..frame.comps.len())
        .map(|i| {
            let c = &frame.comps[i];
            Plane::new(mcu_cols * c.h * 8, mcu_rows * c.v * 8)
        })
        .collect();
    let mut preds = vec![0i32; scan.comps.len()];
    let mut br = Bits::new(entropy);
    let total = mcu_cols * mcu_rows;
    for mcu in 0..total {
        let mx = mcu % mcu_cols;
        let my = mcu / mcu_cols;
        for (si, sc) in scan.comps.iter().enumerate() {
            let comp = &frame.comps[sc.comp];
            let dc = table(&state.dc, sc.dc, "DC")?;
            let ac = table(&state.ac, sc.ac, "AC")?;
            let qt = table(&state.quant, comp.tq, "cuantizacion")?;
            for by in 0..comp.v {
                for bx in 0..comp.h {
                    let coef = decode_block(&mut br, dc, ac, qt, &mut preds[si])?;
                    let px = (mx * comp.h + bx) * 8;
                    let py = (my * comp.v + by) * 8;
                    write_block(&mut planes[sc.comp], px, py, &coef);
                }
            }
        }
        if state.restart > 0 && (mcu + 1) % state.restart == 0 && mcu + 1 < total {
            br.consume_restart()?;
            preds.fill(0);
        }
    }
    compose(frame, &planes)
}

fn decode_single(
    state: &State,
    frame: &Frame,
    scan: &ScanInfo,
    entropy: &[u8],
) -> Result<Image, String> {
    if scan.comps.len() != 1 || scan.comps[0].comp != 0 {
        return Err("escaneo JPEG invalido".into());
    }
    let comp = &frame.comps[0];
    let sc = &scan.comps[0];
    let cw = (frame.width * comp.h).div_ceil(frame.max_h);
    let ch = (frame.height * comp.v).div_ceil(frame.max_v);
    let bw = cw.div_ceil(8);
    let bh = ch.div_ceil(8);
    let mut plane = Plane::new(bw * 8, bh * 8);
    let dc = table(&state.dc, sc.dc, "DC")?;
    let ac = table(&state.ac, sc.ac, "AC")?;
    let qt = table(&state.quant, comp.tq, "cuantizacion")?;
    let mut pred = 0i32;
    let mut br = Bits::new(entropy);
    let total = bw * bh;
    for idx in 0..total {
        let bx = idx % bw;
        let by = idx / bw;
        let coef = decode_block(&mut br, dc, ac, qt, &mut pred)?;
        write_block(&mut plane, bx * 8, by * 8, &coef);
        if state.restart > 0 && (idx + 1) % state.restart == 0 && idx + 1 < total {
            br.consume_restart()?;
            pred = 0;
        }
    }
    compose(frame, &[plane])
}
