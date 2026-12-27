// `Read::read` on a `&[u8]`, which is pointed behind what was read: through a parameter of any reader, of its own
// type, handed on, in a local, and until nothing is left.
use std::io::{self, Read};

fn any<R: Read>(from: &mut R, most: usize) -> io::Result<Vec<u8>> {
    let mut all = Vec::new();
    let mut some = [0u8; 3];
    loop {
        let n = from.read(&mut some)?;
        if n == 0 || all.len() >= most { return Ok(all); }
        all.extend_from_slice(&some[..n]);
        all.push(b'|');
    }
}
fn known(from: &mut &[u8], into: &mut [u8]) -> usize {
    match from.read(into) { Ok(n) => n, Err(_) => 99 }
}
fn twice(from: &mut &[u8]) -> (usize, usize, [u8; 4]) {
    let mut some = [b'-'; 4];
    let first = known(from, &mut some[..2]);
    let second = known(from, &mut some);
    (first, second, some)
}

pub fn run() -> String {
    let mut out = String::new();
    for text in ["abcdefgh", "abc", "ab", ""] { out += &format!("{} ", String::from_utf8(any(&mut text.as_bytes(), 100).unwrap()).unwrap()); }
    let text = b"0123456789".to_vec();
    let mut left: &[u8] = &text;
    out += &format!("{:?} {left:?} ", twice(&mut left));
    let mut some = [7u8; 3];
    let n = left.read(&mut some).unwrap();
    out += &format!("{n} {some:?} {left:?} ");
    let n = left.read(&mut some).unwrap();
    out += &format!("{n} {some:?} {} ", left.is_empty());
    let n = left.read(&mut some).unwrap();
    format!("{out}{n} {some:?} {:?}", text.len())
}
