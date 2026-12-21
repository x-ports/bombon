const HASH_BITS: usize = 15;
const HASH_SIZE: usize = 1 << HASH_BITS;
const WINDOW: usize = 32768;
const WINDOW_MASK: usize = WINDOW - 1;

fn hash3(data: &[u8], i: usize) -> usize {
    let v = ((data[i] as usize) << 10) ^ ((data[i + 1] as usize) << 5) ^ data[i + 2] as usize;
    v & (HASH_SIZE - 1)
}

pub struct Matcher<'a> {
    data: &'a [u8],
    head: Vec<i32>,
    prev: Vec<i32>,
}

impl<'a> Matcher<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            head: vec![-1; HASH_SIZE],
            prev: vec![-1; WINDOW],
        }
    }

    pub fn insert(&mut self, pos: usize) {
        if pos + 2 >= self.data.len() {
            return;
        }
        let h = hash3(self.data, pos);
        self.prev[pos & WINDOW_MASK] = self.head[h];
        self.head[h] = pos as i32;
    }

    pub fn find(&mut self, pos: usize) -> (usize, usize) {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if pos + 2 < self.data.len() {
            let h = hash3(self.data, pos);
            let mut cand = self.head[h];
            let mut chain = 0;
            while cand >= 0 && chain < 64 {
                let c = cand as usize;
                if c >= pos || pos - c > WINDOW {
                    break;
                }
                if self.data[c] == self.data[pos] {
                    let max = (self.data.len() - pos).min(258);
                    let mut len = 0;
                    while len < max && self.data[c + len] == self.data[pos + len] {
                        len += 1;
                    }
                    if len >= 3 && len > best_len {
                        best_len = len;
                        best_dist = pos - c;
                        if len == 258 {
                            break;
                        }
                    }
                }
                let next = self.prev[c & WINDOW_MASK];
                if next >= cand {
                    break;
                }
                cand = next;
                chain += 1;
            }
        }
        self.insert(pos);
        (best_len, best_dist)
    }
}
