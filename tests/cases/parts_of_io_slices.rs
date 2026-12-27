// What a list of `IoSlice` lends, collected and taken as chunks, as rustls' write_vectored.
use std::io::{self, IoSlice};
use std::ops::Deref;

pub enum Chunks<'a> { Single(&'a [u8]), Multiple { chunks: &'a [&'a [u8]], start: usize, end: usize } }

impl<'a> Chunks<'a> {
    pub fn new(chunks: &'a [&'a [u8]]) -> Self {
        if chunks.len() == 1 { Self::Single(chunks[0]) } else { Self::Multiple { chunks, start: 0, end: chunks.iter().map(|c| c.len()).sum() } }
    }
    pub fn copy(&self, to: &mut Vec<u8>) {
        match *self {
            Self::Single(c) => to.extend_from_slice(c),
            Self::Multiple { chunks, start, end } => {
                let mut left = end - start;
                for c in chunks { let n = left.min(c.len()); to.extend_from_slice(&c[..n]); left -= n; }
            }
        }
    }
}

#[derive(Default)]
pub struct Sink { got: Vec<u8>, calls: usize }

impl Sink {
    fn send(&mut self, p: Chunks<'_>) -> Result<usize, String> {
        let before = self.got.len();
        p.copy(&mut self.got);
        self.calls += 1;
        if self.got.len() > 20 { Err("full".into()) } else { Ok(self.got.len() - before) }
    }
}

pub trait Plain {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize>;
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize>;
}

impl Plain for Sink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> { self.send(Chunks::Single(buf)).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)) }
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        let owner: Vec<&[u8]>;
        let payload = match bufs.len() {
            0 => return Ok(0),
            1 => Chunks::Single(bufs[0].deref()),
            _ => {
                owner = bufs.iter().map(|s| s.deref()).collect();
                Chunks::new(&owner)
            }
        };
        self.send(payload).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

pub fn run() -> String {
    let mut s = Sink::default();
    let a = s.write_vectored(&[]).unwrap();
    let b = s.write_vectored(&[IoSlice::new(b"one")]).unwrap();
    let c = s.write_vectored(&[IoSlice::new(b"two"), IoSlice::new(b""), IoSlice::new(b"three")]).unwrap();
    let d = s.write(b"x").unwrap();
    let e = s.write_vectored(&[IoSlice::new(b"0123456"), IoSlice::new(b"789")]).map_err(|e| e.to_string());
    format!("{a} {b} {c} {d} {e:?} {} {:?}", s.calls, String::from_utf8_lossy(&s.got))
}
