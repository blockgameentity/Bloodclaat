// A `&mut` reader is kept two structs deep, in one of the same name in another module, and has moved on when that is done: flate2's `ZlibDecoder`.
use std::io::{self, BufRead, Cursor, Read};

mod buffered {
    use std::io::{self, BufRead, Read};

    pub struct Doubler<R> {
        pub obj: R,
        pub seen: usize,
    }

    impl<R: BufRead> Read for Doubler<R> {
        fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
            let have = self.obj.fill_buf()?;
            let n = have.len().min(into.len());
            for k in 0..n {
                into[k] = have[k].wrapping_mul(2);
            }
            self.obj.consume(n);
            self.seen += n;
            Ok(n)
        }
    }
}

struct Buffer<R> {
    inner: R,
    buf: Vec<u8>,
    at: usize,
}

impl<R: Read> Read for Buffer<R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let n = {
            let have = self.fill_buf()?;
            let n = have.len().min(into.len());
            into[..n].copy_from_slice(&have[..n]);
            n
        };
        self.consume(n);
        Ok(n)
    }
}

impl<R: Read> BufRead for Buffer<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.at == self.buf.len() {
            self.buf.resize(4, 0);
            let n = self.inner.read(&mut self.buf)?;
            self.buf.truncate(n);
            self.at = 0;
        }
        Ok(&self.buf[self.at..])
    }

    fn consume(&mut self, n: usize) {
        self.at += n;
    }
}

struct Doubler<R> {
    inner: buffered::Doubler<Buffer<R>>,
}

impl<R: Read> Doubler<R> {
    fn new(r: R) -> Doubler<R> {
        Doubler { inner: buffered::Doubler { obj: Buffer { inner: r, buf: Vec::new(), at: 0 }, seen: 0 } }
    }
}

impl<R: Read> Read for Doubler<R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.inner.read(into)
    }
}

fn all(reader: &mut Cursor<Vec<u8>>, tail: usize) -> io::Result<Vec<u8>> {
    let mut d = Doubler::new(reader);
    let mut out = vec![0; tail];
    d.read_exact(&mut out)?;
    println!("{}", d.inner.seen);
    Ok(out)
}

fn main() {
    let bytes = vec![1u8, 2, 3, 4, 5, 200];
    let mut c = Cursor::new(bytes);
    println!("{:?}", all(&mut c, 5).unwrap());
    println!("{}", c.position());
    let mut own = Buffer { inner: c, buf: vec![9, 8], at: 0 };
    let mut few = [0; 3];
    println!("{:?} {:?} {:?}", own.read(&mut few).unwrap(), own.read(&mut few).unwrap(), few);
}
