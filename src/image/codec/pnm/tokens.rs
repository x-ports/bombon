pub struct Cursor<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    fn is_ws(b: u8) -> bool {
        matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
    }

    pub fn skip_ws_comments(&mut self) {
        loop {
            while self.peek().is_some_and(Self::is_ws) {
                self.pos += 1;
            }
            if self.peek() == Some(b'#') {
                while let Some(b) = self.peek() {
                    self.pos += 1;
                    if b == b'\n' {
                        break;
                    }
                }
                continue;
            }
            break;
        }
    }

    pub fn token(&mut self) -> Result<String, String> {
        self.skip_ws_comments();
        let start = self.pos;
        while let Some(b) = self.peek() {
            if Self::is_ws(b) || b == b'#' {
                break;
            }
            self.pos += 1;
        }
        if self.pos == start {
            return Err("PNM truncado".into());
        }
        String::from_utf8(self.data[start..self.pos].to_vec())
            .map_err(|_| "token PNM no es UTF-8".into())
    }

    pub fn binary_start(&mut self) {
        if self.peek().is_some_and(Self::is_ws) {
            let c = self.data[self.pos];
            self.pos += 1;
            if c == b'\r' && self.peek() == Some(b'\n') {
                self.pos += 1;
            }
        }
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.data.len() {
            return Err("datos PNM truncados".into());
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    pub fn line(&mut self) -> Result<String, String> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            self.pos += 1;
            if b == b'\n' {
                break;
            }
        }
        let end = self.pos.saturating_sub(1).max(start);
        let raw = &self.data[start..end];
        let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
        String::from_utf8(raw.to_vec()).map_err(|_| "linea PAM invalida".into())
    }
}
