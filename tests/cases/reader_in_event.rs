//! A visitor given an event whose struct reads through the decoder's own reader and count: the decoder goes on from
//! where the visitor stopped.
use std::io::{self, Read, Write};

pub struct Contents<'a, R: ?Sized> {
    size: u64,
    remaining: &'a mut u64,
    reader: &'a mut R,
}

impl<R: Read + ?Sized> Contents<'_, R> {
    fn copy_to(&mut self, writer: &mut (impl Write + ?Sized)) -> io::Result<u64> {
        let mut rest = (&mut *self.reader).take(*self.remaining);
        let copied = io::copy(&mut rest, writer);
        *self.remaining = rest.limit();
        copied
    }
}

impl<R: Read + ?Sized> Read for Contents<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if *self.remaining == 0 {
            return Ok(0);
        }
        let wanted = (*self.remaining).min(buf.len() as u64) as usize;
        let read = self.reader.read(&mut buf[..wanted])?;
        *self.remaining -= read as u64;
        Ok(read)
    }
}

pub enum Event<'a, C> {
    Start(u8),
    File { name: &'a [u8], contents: C },
}

trait Sink {
    fn write_to(self, out: &mut Vec<u8>) -> io::Result<()>;
}

impl<R: Read + ?Sized> Sink for Contents<'_, R> {
    fn write_to(mut self, out: &mut Vec<u8>) -> io::Result<()> {
        self.copy_to(out).map(drop)
    }
}

struct Cursor<'a, R: ?Sized> {
    reader: &'a mut R,
}

impl<R: Read + ?Sized> Cursor<'_, R> {
    fn byte(&mut self) -> io::Result<u8> {
        let mut b = [0u8; 1];
        self.reader.read_exact(&mut b)?;
        Ok(b[0])
    }

    /// Hands over a payload, then skips what the visitor left of it.
    fn stream(&mut self, visit: impl FnOnce(u64, &mut u64, &mut R) -> io::Result<()>) -> io::Result<u64> {
        let size = self.byte()? as u64;
        let mut remaining = size;
        visit(size, &mut remaining, self.reader)?;
        let left = remaining;
        for _ in 0..left {
            self.byte()?;
        }
        Ok(left)
    }
}

fn decode<R, F>(reader: &mut R, mut visitor: F) -> io::Result<Vec<u64>>
where
    R: Read + ?Sized,
    F: for<'e> FnMut(Event<'e, Contents<'e, R>>) -> io::Result<()>,
{
    let mut cursor = Cursor { reader };
    let mut skipped = Vec::new();
    let files = cursor.byte()?;
    visitor(Event::Start(files))?;
    for _ in 0..files {
        let name = [cursor.byte()?];
        let left = cursor.stream(|size, remaining, reader| {
            visitor(Event::File { name: &name, contents: Contents { size, remaining, reader } })
        })?;
        skipped.push(left);
    }
    Ok(skipped)
}

fn main() -> io::Result<()> {
    let mut from = io::Cursor::new(b"\x03a\x03xyzb\x05helloc\x04wxyz-".to_vec());
    let mut out: Vec<u8> = Vec::new();
    let skipped = decode(&mut from, |event| {
        match event {
            Event::Start(n) => out.push(b'0' + n),
            Event::File { name, mut contents } => {
                out.extend_from_slice(name);
                if name == b"b" {
                    let mut two = [0u8; 2];
                    let n = contents.read(&mut two)?;
                    out.extend_from_slice(&two[..n]);
                } else {
                    out.push(b'0' + contents.size as u8);
                    contents.write_to(&mut out)?;
                }
            }
        }
        Ok(())
    })?;
    println!("{:?} {} {}", skipped, String::from_utf8_lossy(&out), from.position());
    Ok(())
}
