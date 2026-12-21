use super::qtables::{parse_dht, parse_dqt};
use super::segments::{parse_dri, parse_sof, seg_len};
use super::sos::parse_sos;
use super::state::State;

pub fn parse(data: &[u8]) -> Result<State, String> {
    if data.len() < 2 || data[0] != 0xFF || data[1] != 0xD8 {
        return Err("firma JPEG invalida".into());
    }
    let mut state = State::new();
    let mut pos = 2usize;
    loop {
        if pos >= data.len() {
            return Err("JPEG sin SOS".into());
        }
        if data[pos] != 0xFF {
            return Err("se esperaba marcador JPEG".into());
        }
        while pos < data.len() && data[pos] == 0xFF {
            pos += 1;
        }
        if pos >= data.len() {
            return Err("JPEG truncado".into());
        }
        let marker = data[pos];
        pos += 1;
        match marker {
            0xD9 => return Err("JPEG sin datos de imagen".into()),
            0x01 | 0xD0..=0xD7 => continue,
            0xC0 | 0xC1 => {
                let (frame, next) = parse_sof(data, pos, marker)?;
                state.frame = Some(frame);
                pos = next;
            }
            0xC2 => return Err("JPEG progresivo no soportado (solo baseline)".into()),
            0xC4 => pos = parse_dht(data, pos, &mut state)?,
            0xDB => pos = parse_dqt(data, pos, &mut state)?,
            0xDD => {
                let (restart, next) = parse_dri(data, pos)?;
                state.restart = restart;
                pos = next;
            }
            0xDA => {
                pos = parse_sos(data, pos, &mut state)?;
                state.data_start = pos;
                return Ok(state);
            }
            0xE0..=0xEF | 0xFE => {
                let len = seg_len(data, pos)?;
                pos += len;
            }
            0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                return Err(format!("SOF JPEG no soportado: 0x{marker:02X}"));
            }
            _ => {
                let len = seg_len(data, pos)?;
                pos += len;
            }
        }
    }
}
