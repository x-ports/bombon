pub struct BitWriter {
    out: Vec<u8>,
    buf: u32,
    nbits: u8,
}

impl BitWriter {
    pub fn new() -> Self {
        Self { out: Vec::new(), buf: 0, nbits: 0 }
    }

    fn push_byte(&mut self, b: u8) {
        self.out.push(b);
        if b == 0xFF {
            self.out.push(0x00);
        }
    }

    pub fn write(&mut self, code: u32, len: u8) {
        for i in (0..len).rev() {
            self.buf = (self.buf << 1) | ((code >> i) & 1);
            self.nbits += 1;
            if self.nbits == 8 {
                let b = self.buf as u8;
                self.push_byte(b);
                self.buf = 0;
                self.nbits = 0;
            }
        }
    }

    pub fn finish(mut self) -> Vec<u8> {
        while self.nbits != 0 {
            self.buf = (self.buf << 1) | 1;
            self.nbits += 1;
            if self.nbits == 8 {
                let b = self.buf as u8;
                self.push_byte(b);
                self.buf = 0;
                self.nbits = 0;
            }
        }
        self.out
    }
}
