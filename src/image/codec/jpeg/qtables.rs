use super::huffman::HuffTable;
use super::segments::payload;
use super::state::State;

pub fn parse_dqt(data: &[u8], pos: usize, state: &mut State) -> Result<usize, String> {
    let (p, next) = payload(data, pos)?;
    let mut i = 0usize;
    while i < p.len() {
        let pq_tq = p[i];
        i += 1;
        let pq = pq_tq >> 4;
        let tq = (pq_tq & 0x0F) as usize;
        if tq >= 4 {
            return Err("id de tabla de cuantizacion invalido".into());
        }
        let size = match pq {
            0 => 64,
            1 => 128,
            _ => return Err("precision DQT invalida".into()),
        };
        if i + size > p.len() {
            return Err("DQT JPEG truncado".into());
        }
        let mut vals = [0u16; 64];
        for k in 0..64 {
            vals[k] = if pq == 0 {
                p[i + k] as u16
            } else {
                u16::from_be_bytes([p[i + 2 * k], p[i + 2 * k + 1]])
            };
        }
        state.quant[tq] = Some(vals);
        i += size;
    }
    Ok(next)
}

pub fn parse_dht(data: &[u8], pos: usize, state: &mut State) -> Result<usize, String> {
    let (p, next) = payload(data, pos)?;
    let mut i = 0usize;
    while i < p.len() {
        let tc_th = p[i];
        i += 1;
        let tc = tc_th >> 4;
        let th = (tc_th & 0x0F) as usize;
        if tc > 1 || th >= 4 || i + 16 > p.len() {
            return Err("cabecera DHT invalida".into());
        }
        let mut counts = [0u8; 16];
        counts.copy_from_slice(&p[i..i + 16]);
        i += 16;
        let total: usize = counts.iter().map(|&c| c as usize).sum();
        if total > 256 || i + total > p.len() {
            return Err("DHT JPEG truncado".into());
        }
        let symbols = p[i..i + total].to_vec();
        i += total;
        let table = HuffTable::new(counts, symbols)?;
        if tc == 0 {
            state.dc[th] = Some(table);
        } else {
            state.ac[th] = Some(table);
        }
    }
    Ok(next)
}
