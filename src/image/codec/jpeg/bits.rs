pub struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
    buf: u8,
    nbits: u8,
}

impl<'a> Bits<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0, buf: 0, nbits: 0 }
    }

    fn next_byte(&mut self) -> Result<u8, String> {
        if self.pos >= self.data.len() {
            return Err("datos JPEG truncados".into());
        }
        let b = self.data[self.pos];
        self.pos += 1;
        if b == 0xFF {
            let next = *self.data.get(self.pos).ok_or("JPEG truncado tras 0xFF")?;
            if next == 0x00 {
                self.pos += 1;
                return Ok(0xFF);
            }
            return Err(format!("marcador JPEG inesperado 0xFF{next:02X} en scan"));
        }
        Ok(b)
    }

    pub fn read_bit(&mut self) -> Result<u32, String> {
        if self.nbits == 0 {
            self.buf = self.next_byte()?;
            self.nbits = 8;
        }
        self.nbits -= 1;
        Ok(((self.buf >> self.nbits) & 1) as u32)
    }

    pub fn read_bits(&mut self, n: u8) -> Result<u32, String> {
        let mut v = 0u32;
        for _ in 0..n {
            v = (v << 1) | self.read_bit()?;
        }
        Ok(v)
    }

    pub fn receive_extend(&mut self, s: u8) -> Result<i32, String> {
        if s == 0 {
            return Ok(0);
        }
        let v = self.read_bits(s)? as i32;
        if v < (1 << (s - 1)) {
            Ok(v - ((1 << s) - 1))
        } else {
            Ok(v)
        }
    }

    pub fn consume_restart(&mut self) -> Result<(), String> {
        self.nbits = 0;
        if self.pos + 2 > self.data.len() {
            return Err("falta marcador RST".into());
        }
        if self.data[self.pos] != 0xFF || !(0xD0..=0xD7).contains(&self.data[self.pos + 1]) {
            return Err("se esperaba marcador RST".into());
        }
        self.pos += 2;
        Ok(())
    }
}
