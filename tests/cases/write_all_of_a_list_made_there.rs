//! `write_all` with a list made in the call, on a writer that leaves it to the trait: its first item is a number
//! whose type only the list says.
use std::io::{self, Write};

struct Slow {
    got: Vec<u8>,
}

impl Write for Slow {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = buf.len().min(1);
        self.got.extend_from_slice(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn escape(w: &mut Slow, c: u8) -> io::Result<()> {
    match c {
        0..=31 => {
            let bytes = &[b'\\', b'u', b'0' + (c >> 4), b'0' + (c & 15)];
            w.write_all(bytes)
        }
        b'"' | b'\\' => w.write_all(&[b'\\', c]),
        _ => w.write_all(&[c]),
    }
}

fn main() {
    let mut w = Slow { got: Vec::new() };
    for c in b"a\"b\\\x13" {
        escape(&mut w, *c).unwrap();
    }
    w.write_all(&[]).unwrap();
    w.write_all(&[1, 2, 255]).unwrap();
    println!("{:?}", w.got);
}
