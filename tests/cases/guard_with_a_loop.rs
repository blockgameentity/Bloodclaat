//! A guard that asks something of every item of a part of a list.
fn skip(rem: &[u8]) -> Result<usize, String> {
    let mut i = 1;
    loop {
        match rem.get(i) {
            None => return Err("unterminated".into()),
            Some(b'"') => {
                i += 1;
                break;
            }
            Some(b'\\') => match rem.get(i + 1) {
                Some(b'"' | b'\\' | b'n') => i += 2,
                Some(b'u') if rem.get(i + 2..i + 6).is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)) => {
                    i += 6;
                }
                _ => return Err(format!("escape at {i}")),
            },
            Some(b) if *b < 0x20 => return Err("control".into()),
            Some(_) => i += 1,
        }
    }
    Ok(i)
}

pub fn run() -> String {
    format!("{:?} {:?} {:?} {:?} {:?}", skip(b"\"ab\\n\" x"), skip(b"\"\\u00e9\""), skip(b"\"\\u0zz9\""), skip(b"\"\\u00"), skip(b"\"a\x01\""))
}
