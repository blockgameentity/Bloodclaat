// A struct keeps a closure that changes what it captured by `&mut`, and is written to with `write!`:
// an error of the closure is kept beside it, as anstream's `Adapter` does.
use std::io::Write;

pub(crate) struct Adapter<W>
where
    W: FnMut(&[u8]) -> std::io::Result<()>,
{
    writer: W,
    error: std::io::Result<()>,
}

impl<W> Adapter<W>
where
    W: FnMut(&[u8]) -> std::io::Result<()>,
{
    pub(crate) fn new(writer: W) -> Self { Adapter { writer, error: Ok(()) } }

    pub(crate) fn write_fmt(mut self, fmt: std::fmt::Arguments<'_>) -> std::io::Result<()> {
        match std::fmt::write(&mut self, fmt) {
            Ok(()) => Ok(()),
            Err(..) => {
                if self.error.is_err() {
                    self.error
                } else {
                    Err(std::io::Error::new(std::io::ErrorKind::Other, "formatter error"))
                }
            }
        }
    }
}

impl<W> std::fmt::Write for Adapter<W>
where
    W: FnMut(&[u8]) -> std::io::Result<()>,
{
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        match (self.writer)(s.as_bytes()) {
            Ok(()) => Ok(()),
            Err(e) => {
                self.error = Err(e);
                Err(std::fmt::Error)
            }
        }
    }
}

pub struct Room {
    pub kept: Vec<u8>,
    pub left: usize,
}

impl Write for Room {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if buf.len() > self.left {
            return Err(std::io::Error::new(std::io::ErrorKind::Other, "full"));
        }
        self.left -= buf.len();
        self.kept.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    fn write_fmt(&mut self, args: std::fmt::Arguments<'_>) -> std::io::Result<()> {
        let write_all = |buf: &[u8]| self.write_all(buf);
        Adapter::new(write_all).write_fmt(args)
    }
}

fn put(raw: &mut Room, calls: &mut u32, buf: &[u8]) -> std::io::Result<()> {
    *calls += 1;
    raw.write_all(buf)
}

/// Counts what it hands on: the closure captures two fields and is written where it is given.
pub struct Counted {
    pub raw: Room,
    pub calls: u32,
}

impl Counted {
    pub fn say(&mut self, args: std::fmt::Arguments<'_>) -> std::io::Result<()> {
        let error = "a local of the same name as the field";
        let raw = &mut self.raw;
        let calls = &mut self.calls;
        let done = Adapter::new(|buf: &[u8]| put(raw, calls, buf)).write_fmt(args);
        if error.is_empty() { Ok(()) } else { done }
    }
}

fn put_after(raw: &mut Room, s: &str, buf: &[u8]) -> std::io::Result<()> {
    raw.write_all(s.as_bytes())?;
    raw.write_all(buf)
}

/// The closure captures an `s`, which is also what the writer calls the text it is given.
pub fn marked(raw: &mut Room, s: &str, args: std::fmt::Arguments<'_>) -> std::io::Result<()> {
    Adapter::new(|buf: &[u8]| put_after(raw, s, buf)).write_fmt(args)
}
