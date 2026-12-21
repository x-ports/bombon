use super::segments::payload;
use super::state::{ScanComp, ScanInfo, State};

pub fn parse_sos(data: &[u8], pos: usize, state: &mut State) -> Result<usize, String> {
    let (p, next) = payload(data, pos)?;
    if p.is_empty() {
        return Err("SOS JPEG vacio".into());
    }
    let ns = p[0] as usize;
    if ns == 0 || p.len() < 1 + 2 * ns + 3 {
        return Err("SOS JPEG truncado".into());
    }
    let frame = state.frame.as_ref().ok_or("SOS antes de SOF")?;
    if ns > frame.comps.len() {
        return Err("SOS con demasiados componentes".into());
    }
    let mut comps: Vec<ScanComp> = Vec::with_capacity(ns);
    for i in 0..ns {
        let id = p[1 + 2 * i];
        let sel = p[2 + 2 * i];
        let dc = (sel >> 4) as usize;
        let ac = (sel & 0x0F) as usize;
        if dc >= 4 || ac >= 4 {
            return Err("selector de tabla Huffman invalido".into());
        }
        let idx = frame
            .comps
            .iter()
            .position(|c| c.id == id)
            .ok_or("componente SOS desconocido")?;
        if comps.iter().any(|c| c.comp == idx) {
            return Err("componente SOS duplicado".into());
        }
        comps.push(ScanComp { comp: idx, dc, ac });
    }
    let base = 1 + 2 * ns;
    let (ss, se, ahal) = (p[base], p[base + 1], p[base + 2]);
    if ss != 0 || se != 63 || ahal != 0 {
        return Err("JPEG progresivo o no secuencial no soportado".into());
    }
    state.scan = Some(ScanInfo { comps });
    Ok(next)
}
