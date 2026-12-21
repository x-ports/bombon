use super::bits::BitReader;

pub struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    pub fn from_lengths(lengths: &[u8]) -> Result<Self, String> {
        let mut counts = [0u16; 16];
        let mut total = 0usize;
        for &l in lengths {
            if l > 15 {
                return Err("longitud Huffman invalida".into());
            }
            if l > 0 {
                counts[l as usize] += 1;
                total += 1;
            }
        }
        let mut left = 1i32;
        for len in 1..=15 {
            left = (left << 1) - counts[len] as i32;
            if left < 0 {
                return Err("arbol Huffman sobre-suscrito".into());
            }
        }
        let mut offsets = [0u16; 16];
        let mut sum = 0u16;
        for len in 1..=15 {
            offsets[len] = sum;
            sum += counts[len];
        }
        let mut symbols = vec![0u16; total];
        for (sym, &len) in lengths.iter().enumerate() {
            if len > 0 {
                let idx = offsets[len as usize] as usize;
                symbols[idx] = sym as u16;
                offsets[len as usize] += 1;
            }
        }
        Ok(Self { counts, symbols })
    }

    pub fn decode(&self, br: &mut BitReader<'_>) -> Result<u16, String> {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0i32;
        for len in 1..=15 {
            code |= br.read_bit()? as i32;
            let count = self.counts[len] as i32;
            if code - count < first {
                let i = index + (code - first);
                return self
                    .symbols
                    .get(i as usize)
                    .copied()
                    .ok_or_else(|| "simbolo Huffman invalido".into());
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        Err("codigo Huffman invalido".into())
    }
}
