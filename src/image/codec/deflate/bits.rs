pub struct BitReader<'a> {
    data: &'a [u8],
    byte: usize,
    bit: u8,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, byte: 0, bit: 0 }
    }

    pub fn read_bit(&mut self) -> Result<u32, String> {
        if self.byte >= self.data.len() {
            return Err("flujo deflate truncado".into());
        }
        let b = (self.data[self.byte] >> self.bit) & 1;
        self.bit += 1;
        if self.bit == 8 {
            self.bit = 0;
            self.byte += 1;
        }
        Ok(b as u32)
    }

    pub fn read_bits(&mut self, n: u8) -> Result<u32, String> {
        let mut v = 0u32;
        for i in 0..n {
            v |= self.read_bit()? << i;
        }
        Ok(v)
    }

    pub fn align_byte(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.byte += 1;
        }
    }

    pub fn byte_pos(&self) -> usize {
        self.byte
    }

    pub fn take_aligned(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.bit != 0 {
            return Err("lectura alineada con bits pendientes".into());
        }
        let end = self.byte.checked_add(n).ok_or("desbordamiento deflate")?;
        let s = self.data.get(self.byte..end).ok_or("flujo deflate truncado")?;
        self.byte = end;
        Ok(s)
    }
}

pub struct BitWriter {
    out: Vec<u8>,
    buf: u8,
    nbits: u8,
}

impl BitWriter {
    pub fn new() -> Self {
        Self { out: Vec::new(), buf: 0, nbits: 0 }
    }

    fn bit(&mut self, b: u32) {
        self.buf |= ((b & 1) as u8) << self.nbits;
        self.nbits += 1;
        if self.nbits == 8 {
            self.out.push(self.buf);
            self.buf = 0;
            self.nbits = 0;
        }
    }

    pub fn write_bits(&mut self, val: u32, n: u8) {
        for i in 0..n {
            self.bit((val >> i) & 1);
        }
    }

    pub fn write_huff(&mut self, code: u32, len: u8) {
        for i in (0..len).rev() {
            self.bit((code >> i) & 1);
        }
    }

    pub fn finish(mut self) -> Vec<u8> {
        if self.nbits > 0 {
            self.out.push(self.buf);
        }
        self.out
    }
}
