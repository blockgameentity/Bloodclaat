//! `io::empty()`: named, handed to a function generic over `Read`, behind a `dyn Read` and kept in a
//! struct that is generic over its reader.
use std::io::{self, Read, Write};

struct Body<R> {
    from: R,
    len: usize,
}

impl Body<io::Empty> {
    fn none() -> Self {
        Body { from: io::empty(), len: 0 }
    }
}

impl<R: Read> Body<R> {
    fn all(mut self) -> io::Result<Vec<u8>> {
        let mut out = vec![7];
        self.from.read_to_end(&mut out)?;
        out.push(self.len as u8);
        Ok(out)
    }
}

fn first<R: Read>(mut r: R) -> io::Result<u8> {
    let mut b = [0u8; 1];
    r.read_exact(&mut b)?;
    Ok(b[0])
}

fn text(r: &mut dyn Read) -> io::Result<usize> {
    let mut s = String::from("s");
    r.read_to_string(&mut s)?;
    Ok(s.len())
}

pub fn run() -> String {
    let mut out = String::new();
    let mut none = io::empty();
    let mut buf = [1u8; 4];
    out += &format!("{:?} {buf:?}\n", none.read(&mut buf).unwrap());
    out += &format!("{:?}\n", none.write(b"gone").unwrap());
    out += &format!("{:?}\n", none.read_exact(&mut buf[..0]).is_ok());
    out += &format!("{:?}\n", first(io::empty()).map_err(|e| (e.kind(), e.to_string())));
    out += &format!("{:?}\n", text(&mut none).unwrap());
    out += &format!("{:?}\n", Body::none().all().unwrap());
    out
}
