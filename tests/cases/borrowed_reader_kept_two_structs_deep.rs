// A `&mut` reader over borrowed bytes is kept two structs deep: a cursor, and a struct that moves its own slice on.
use std::io::{Cursor, Read};

mod inner {
    pub struct Counted<R> {
        pub obj: R,
        pub seen: usize,
    }
}

struct Counted<R> {
    inner: inner::Counted<R>,
}

impl<R: Read> Counted<R> {
    fn new(r: R) -> Counted<R> {
        Counted { inner: inner::Counted { obj: r, seen: 0 } }
    }

    fn step(&mut self, into: &mut [u8]) -> usize {
        let n = self.inner.obj.read(into).unwrap();
        self.inner.seen += n;
        n
    }
}

struct Bytes<'a> {
    left: &'a [u8],
}

impl Read for Bytes<'_> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let n = self.left.len().min(into.len());
        into[..n].copy_from_slice(&self.left[..n]);
        self.left = &self.left[n..];
        Ok(n)
    }
}

fn first_own(reader: &mut Bytes) -> usize {
    let mut d = Counted::new(reader);
    let mut out = [0; 3];
    d.step(&mut out);
    d.inner.seen + usize::from(out[2])
}

fn first(reader: &mut Cursor<&[u8]>) -> usize {
    let mut d = Counted::new(reader);
    let mut out = [0; 2];
    d.step(&mut out);
    d.step(&mut out);
    d.inner.seen
}

fn main() {
    let bytes = [1u8, 2, 3, 4, 5];
    let mut c = Cursor::new(&bytes[..]);
    println!("{} {}", first(&mut c), c.position());
    let mut own = Bytes { left: &bytes };
    println!("{} {:?}", first_own(&mut own), own.left);
}
