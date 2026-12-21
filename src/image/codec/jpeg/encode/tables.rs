use super::huffman_data::{
    AC_CHR_BITS, AC_CHR_VALS, AC_LUM_BITS, AC_LUM_VALS, DC_CHR_BITS, DC_CHR_VALS, DC_LUM_BITS,
    DC_LUM_VALS,
};

#[derive(Clone, Copy)]
pub struct EncodeTable {
    codes: [u32; 256],
    lens: [u8; 256],
}

impl EncodeTable {
    fn from_spec(bits: &[u8; 16], vals: &[u8]) -> Self {
        let mut codes = [0u32; 256];
        let mut lens = [0u8; 256];
        let mut code = 0u32;
        let mut k = 0usize;
        for (i, &count) in bits.iter().enumerate() {
            let len = (i + 1) as u8;
            for _ in 0..count {
                let sym = vals[k] as usize;
                codes[sym] = code;
                lens[sym] = len;
                code += 1;
                k += 1;
            }
            code <<= 1;
        }
        Self { codes, lens }
    }

    pub fn get(&self, sym: u8) -> (u32, u8) {
        (self.codes[sym as usize], self.lens[sym as usize])
    }
}

pub struct HuffTables {
    pub dc: [EncodeTable; 2],
    pub ac: [EncodeTable; 2],
}

impl HuffTables {
    pub fn standard() -> Self {
        Self {
            dc: [
                EncodeTable::from_spec(&DC_LUM_BITS, &DC_LUM_VALS),
                EncodeTable::from_spec(&DC_CHR_BITS, &DC_CHR_VALS),
            ],
            ac: [
                EncodeTable::from_spec(&AC_LUM_BITS, &AC_LUM_VALS),
                EncodeTable::from_spec(&AC_CHR_BITS, &AC_CHR_VALS),
            ],
        }
    }
}
