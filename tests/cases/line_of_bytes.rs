//! A line kept as a slice: its end trimmed by slice patterns, and a
//! preamble skipped by a guard that lends, as base64ct and pem-rfc7468 read theirs.
const BOUNDARY: &[u8] = b"-----BEGIN ";

struct Line<'i> { remaining: &'i [u8] }

impl<'i> Line<'i> {
    fn new(remaining: &'i [u8]) -> Self { Line { remaining } }

    fn trim_end(&self) -> Self {
        Line::new(match self.remaining {
            [line @ .., 13, 10] => line,
            [line @ .., 13] => line,
            [line @ .., 10] => line,
            line => line,
        })
    }
}

fn strip_preamble(mut bytes: &[u8]) -> Result<&[u8], String> {
    if bytes.starts_with(BOUNDARY) { return Ok(bytes); }
    while let Some((byte, remaining)) = bytes.split_first() {
        match *byte {
            0 => { return Err("nul".to_string()); }
            10 if remaining.starts_with(BOUNDARY) => { return Ok(remaining); }
            _ => (),
        }
        bytes = remaining;
    }
    Err("none".to_string())
}

pub fn run() -> String {
    let mut out = String::new();
    for text in ["x\r\n", "xy\r", "xyz\n", "w"] { out += &format!(" {:?}", Line::new(text.as_bytes()).trim_end().remaining); }
    for text in ["-----BEGIN A", "note\nmore\n-----BEGIN B", "a\0", "nothing"] { out += &format!(" {:?}", strip_preamble(text.as_bytes()).map(|b| b.len())); }
    out
}
