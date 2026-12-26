//! `write_all` on writers of the program that have only `write`: short writes, one that takes nothing, an interrupted one.
use std::io::{self, Write};

struct Short {
    out: Vec<u8>,
    calls: u32,
    room: usize,
}

impl Write for Short {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        if self.calls == 2 {
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        if buf.first() == Some(&b'!') {
            return Err(io::Error::other("bang"));
        }
        let n = buf.len().min(3).min(self.room - self.out.len());
        self.out.extend_from_slice(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Counts what goes through to another writer.
struct Counted<W> {
    inner: W,
    len: usize,
}

impl<W: Write> Write for Counted<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.len += n;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

fn token(w: &mut (impl Write + ?Sized), bytes: &[u8]) -> io::Result<()> {
    w.write_all(&(bytes.len() as u64).to_le_bytes()[..1])?;
    w.write_all(bytes)?;
    w.write_all(&[0; 7][..bytes.len() % 4])
}

fn main() {
    let mut s = Short { out: Vec::new(), calls: 0, room: 24 };
    println!("{:?}", s.write_all(b"").is_ok());
    println!("{:?} {}", s.write_all(b"hello world").is_ok(), s.calls);
    println!("{:?}", token(&mut s, b"abcde").is_ok());
    println!("{:?}", s.write_all(b"!x").map_err(|e| e.to_string()));
    let full = s.write_all(b"0123456789").unwrap_err();
    println!("{:?} {}", full.kind(), full);
    println!("{:?} {}", s.out, s.calls);
    let mut c = Counted { inner: Short { out: Vec::new(), calls: 0, room: 100 }, len: 0 };
    token(&mut c, b"counted").unwrap();
    c.write_all(b" on").unwrap();
    c.flush().unwrap();
    println!("{} {:?}", c.len, c.inner.out);
    let mut v = Counted { inner: Vec::new(), len: 0 };
    token(&mut v, b"vec").unwrap();
    v.flush().unwrap();
    println!("{} {:?}", v.len, v.inner);
}
