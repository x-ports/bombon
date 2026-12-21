use super::bits::Bits;

#[derive(Clone)]
pub struct HuffTable {
    counts: [u16; 17],
    mincode: [i32; 17],
    maxcode: [i32; 17],
    valptr: [usize; 17],
    symbols: Vec<u8>,
}

impl HuffTable {
    pub fn new(counts: [u8; 16], symbols: Vec<u8>) -> Result<Self, String> {
        let mut c = [0u16; 17];
        let mut total = 0usize;
        for len in 1..=16 {
            c[len] = counts[len - 1] as u16;
            total += c[len] as usize;
        }
        if total != symbols.len() || total > 256 {
            return Err("tabla Huffman JPEG invalida".into());
        }
        let mut mincode = [0i32; 17];
        let mut maxcode = [-1i32; 17];
        let mut valptr = [0usize; 17];
        let mut code = 0i32;
        let mut k = 0usize;
        for len in 1..=16 {
            let n = c[len] as usize;
            if n > 0 {
                valptr[len] = k;
                mincode[len] = code;
                let last = code + n as i32 - 1;
                if last >= (1 << len) {
                    return Err("tabla Huffman JPEG sobre-suscrita".into());
                }
                maxcode[len] = last;
                k += n;
            }
            code = (code + n as i32) << 1;
        }
        Ok(Self { counts: c, mincode, maxcode, valptr, symbols })
    }

    pub fn decode(&self, br: &mut Bits<'_>) -> Result<u8, String> {
        let mut code = 0i32;
        for len in 1..=16 {
            code = (code << 1) | br.read_bit()? as i32;
            if code >= self.mincode[len] && code <= self.maxcode[len] {
                let idx = self.valptr[len] + (code - self.mincode[len]) as usize;
                return self
                    .symbols
                    .get(idx)
                    .copied()
                    .ok_or_else(|| "simbolo Huffman JPEG invalido".into());
            }
        }
        let _ = self.counts;
        Err("codigo Huffman JPEG invalido".into())
    }
}
