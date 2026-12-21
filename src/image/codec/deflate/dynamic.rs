use super::bits::BitReader;
use super::huffman::Huffman;
use super::tables::CL_ORDER;

pub fn read_dynamic(br: &mut BitReader<'_>) -> Result<(Huffman, Huffman), String> {
    let hlit = br.read_bits(5)? as usize + 257;
    let hdist = br.read_bits(5)? as usize + 1;
    let hclen = br.read_bits(4)? as usize + 4;
    if hlit > 286 || hdist > 30 {
        return Err("cabecera dinamica fuera de rango".into());
    }
    let mut cl_lengths = [0u8; 19];
    for &idx in CL_ORDER.iter().take(hclen) {
        cl_lengths[idx] = br.read_bits(3)? as u8;
    }
    let cl = Huffman::from_lengths(&cl_lengths)?;
    let total = hlit + hdist;
    let mut lengths = Vec::with_capacity(total);
    while lengths.len() < total {
        let sym = cl.decode(br)?;
        match sym {
            0..=15 => lengths.push(sym as u8),
            16 => {
                let prev = *lengths.last().ok_or("repeticion sin previo")?;
                let n = br.read_bits(2)? as usize + 3;
                lengths.extend(std::iter::repeat_n(prev, n));
            }
            17 => {
                let n = br.read_bits(3)? as usize + 3;
                lengths.extend(std::iter::repeat_n(0u8, n));
            }
            18 => {
                let n = br.read_bits(7)? as usize + 11;
                lengths.extend(std::iter::repeat_n(0u8, n));
            }
            _ => return Err("simbolo de longitud invalido".into()),
        }
    }
    if lengths.len() > total {
        return Err("longitudes Huffman desbordadas".into());
    }
    let lit = Huffman::from_lengths(&lengths[..hlit])?;
    let dist = Huffman::from_lengths(&lengths[hlit..])?;
    Ok((lit, dist))
}
