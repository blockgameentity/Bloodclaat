//! A writer that holds a `&mut` of its maker, made by a function that may fail, with a `Drop` that
//! writes to what it holds and an end that takes it by value, as an archive library's `PayloadWriter`.
use std::io::{self, Read, Write};

/// Hands out two bytes at a time.
struct Source {
    data: Vec<u8>,
    at: usize,
}

impl Read for Source {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min(2).min(self.data.len() - self.at);
        buf[..n].copy_from_slice(&self.data[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

struct Core<W, N> {
    writer: W,
    names: N,
    poisoned: bool,
    done: u32,
}

struct Payload<'a, W, N> {
    core: &'a mut Core<W, N>,
    expected: u64,
    written: u64,
    finished: bool,
}

impl<W: Write, N> Core<W, N> {
    fn new(mut writer: W, names: N) -> Result<Self, String> {
        writer.write_all(b"<").map_err(|e| e.to_string())?;
        Ok(Core { writer, names, poisoned: false, done: 0 })
    }

    fn check(&self) -> Result<(), String> {
        if self.poisoned { Err("poisoned".to_string()) } else { Ok(()) }
    }

    fn start(&mut self, name: &str) -> Result<bool, String> {
        self.check()?;
        self.writer.write_all(name.as_bytes()).map_err(|e| e.to_string())?;
        if name == "bad" { Err("bad name".to_string()) } else { Ok(true) }
    }

    fn regular(&mut self, name: &str, size: u64, contents: &mut Source) -> Result<(), String> {
        let mut payload = Payload::start(self, name, size)?;
        io::copy(contents, &mut payload).map_err(|e| e.to_string())?;
        payload.flush().map_err(|e| e.to_string())?;
        payload.finish()
    }
}

impl<'a, W: Write, N> Payload<'a, W, N> {
    fn start(core: &'a mut Core<W, N>, name: &str, size: u64) -> Result<Self, String> {
        let named = core.start(name)?;
        assert!(named);
        Ok(Self { core, expected: size, written: 0, finished: false })
    }

    fn finish(mut self) -> Result<(), String> {
        self.core.check()?;
        if self.written != self.expected {
            self.core.poisoned = true;
            return Err(format!("{} of {}", self.written, self.expected));
        }
        self.core.done += 1;
        self.finished = true;
        Ok(())
    }
}

impl<W: Write, N> Write for Payload<'_, W, N> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.core.poisoned {
            return Err(io::Error::other("is poisoned"));
        }
        if buf.len() as u64 > self.expected - self.written {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "too long"));
        }
        let n = self.core.writer.write(buf)?;
        self.written += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.core.writer.flush()
    }
}

impl<W, N> Drop for Payload<'_, W, N> {
    fn drop(&mut self) {
        if !self.finished {
            self.core.poisoned = true;
        }
    }
}

fn run(name: &str, size: u64, data: &[u8]) {
    let mut core = match Core::new(Vec::new(), 7u8) {
        Ok(core) => core,
        Err(e) => return println!("{e}"),
    };
    let mut from = Source { data: data.to_vec(), at: 0 };
    println!("{:?} {}", core.regular(name, size, &mut from), from.at);
    let mut more = Source { data: b"xy".to_vec(), at: 0 };
    println!("{:?} {}", core.regular("again", 2, &mut more), more.at);
    println!("{} {} {}", core.poisoned, core.done, core.names);
    println!("{:?}", String::from_utf8_lossy(&core.writer));
}

fn main() {
    run("a", 3, b"abc");
    run("short", 5, b"abc");
    run("long", 2, b"abc");
    run("bad", 3, b"abc");
}
