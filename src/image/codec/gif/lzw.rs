use super::lzw_bits::LsbBits;

pub fn decode(data: &[u8], min_code_size: u8, expected: usize) -> Result<Vec<u8>, String> {
    if !(1..=11).contains(&min_code_size) {
        return Err("tamano de codigo LZW invalido".into());
    }
    let clear = 1u16 << min_code_size;
    let end = clear + 1;
    let mut code_size = min_code_size + 1;
    let mut next = end + 1;
    let mut prefix = [0u16; 4096];
    let mut suffix = [0u8; 4096];
    for (i, s) in suffix.iter_mut().enumerate().take(clear as usize) {
        *s = i as u8;
    }
    let mut stack = [0u8; 4096];
    let mut out = Vec::with_capacity(expected.min(1 << 20));
    let mut bits = LsbBits::new(data);
    let mut old: Option<u16> = None;
    let mut first_char = 0u8;
    while let Some(raw) = bits.read(code_size) {
        if raw == clear {
            code_size = min_code_size + 1;
            next = end + 1;
            old = None;
            continue;
        }
        if raw == end {
            break;
        }
        if old.is_none() {
            if raw >= clear {
                return Err("primer codigo LZW invalido".into());
            }
            let ch = suffix[raw as usize];
            out.push(ch);
            old = Some(raw);
            first_char = ch;
            continue;
        }
        let in_code = raw;
        let mut code = raw;
        let mut sp = 0usize;
        if code >= next {
            if code > next {
                return Err("codigo LZW fuera de tabla".into());
            }
            stack[sp] = first_char;
            sp += 1;
            code = old.unwrap();
        }
        while code >= clear {
            if code >= next || sp >= stack.len() {
                return Err("cadena LZW corrupta".into());
            }
            stack[sp] = suffix[code as usize];
            sp += 1;
            code = prefix[code as usize];
        }
        first_char = suffix[code as usize];
        if sp >= stack.len() {
            return Err("pila LZW desbordada".into());
        }
        stack[sp] = first_char;
        sp += 1;
        while sp > 0 {
            sp -= 1;
            out.push(stack[sp]);
        }
        if next < 4096 {
            prefix[next as usize] = old.unwrap();
            suffix[next as usize] = first_char;
            next += 1;
            if next == (1u16 << code_size) && code_size < 12 {
                code_size += 1;
            }
        }
        old = Some(in_code);
        if out.len() >= expected {
            break;
        }
    }
    if out.len() < expected {
        return Err(format!(
            "GIF incompleto: {} pixeles, se esperaban {expected}",
            out.len()
        ));
    }
    out.truncate(expected);
    Ok(out)
}
