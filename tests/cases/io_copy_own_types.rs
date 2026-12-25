//! `io::copy` between a program's own readers and writers: short writes, `Interrupted`, errors.

use std::io::{self, Read, Write};

struct Flaky {
    data: Vec<u8>,
    at: usize,
    calls: u32,
    fail_at: usize,
}

impl Read for Flaky {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.calls += 1;
        if self.calls == 2 {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "again"));
        }
        if self.at >= self.fail_at {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "broken"));
        }
        let mut n = 0;
        while n < 5 && n < into.len() && self.at < self.data.len() {
            into[n] = self.data[self.at];
            self.at += 1;
            n += 1;
        }
        Ok(n)
    }
}

struct Short {
    out: Vec<u8>,
    writes: u32,
}

impl Write for Short {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        let n = if bytes.len() < 3 { bytes.len() } else { 3 };
        for i in 0..n {
            self.out.push(bytes[i]);
        }
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writes += 100;
        Ok(())
    }
}

struct Holder<W> {
    inner: W,
}

impl<W: Write> Write for Holder<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.inner.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

fn flaky(fail_at: usize) -> Flaky {
    let data: Vec<u8> = (0..23u8).collect();
    Flaky { data, at: 0, calls: 0, fail_at }
}

fn show(result: io::Result<u64>) -> String {
    match result {
        Ok(n) => format!("ok {n}"),
        Err(e) => format!("err {:?} {e}", e.kind()),
    }
}

fn through(from: &mut dyn Read, to: &mut Short) -> io::Result<u64> {
    io::copy(from, to)
}

fn pipe<R: Read, W: Write>(from: &mut R, to: &mut W) -> String {
    show(io::copy(from, to))
}

fn files(to: &mut dyn Write) -> io::Result<u64> {
    let path = std::env::temp_dir().join("bloodclaat_io_copy_case");
    let target = path.with_extension("out");
    std::fs::write(&path, b"between two files")?;
    let mut from = std::fs::File::open(&path)?;
    let mut into = std::fs::File::create(&target)?;
    let first = io::copy(&mut from, &mut into)?;
    drop(into);
    let mut again = std::fs::File::open(&target)?;
    let second = io::copy(&mut again, to)?;
    std::fs::remove_file(&path)?;
    std::fs::remove_file(&target)?;
    Ok(first * 1000 + second)
}

pub fn run() -> String {
    let mut out = String::new();
    for fail_at in [100, 10] {
        let mut from = flaky(fail_at);
        let mut to = Short { out: Vec::new(), writes: 0 };
        let got = io::copy(&mut from, &mut to);
        out.push_str(&format!("{} {:?} {} {}\n", show(got), to.out, to.writes, from.calls));
    }
    let mut from = flaky(15);
    let mut to = Holder { inner: Vec::new() };
    let got = io::copy(&mut from, &mut to);
    let flushed = to.flush().is_ok();
    out.push_str(&format!("{} {:?} {flushed}\n", show(got), to.inner));
    let mut from = flaky(100);
    let mut to = Short { out: Vec::new(), writes: 0 };
    let got = through(&mut from, &mut to);
    out.push_str(&format!("{} {:?} {}\n", show(got), to.out, to.writes));
    let mut from = flaky(100);
    let mut to = Vec::new();
    out.push_str(&format!("{} {:?}\n", pipe(&mut from, &mut to), to));
    let mut from = flaky(12);
    let mut to = Short { out: Vec::new(), writes: 0 };
    let got = pipe(&mut from, &mut to);
    out.push_str(&format!("{got} {:?} {}\n", to.out, to.writes));
    let mut to = Short { out: Vec::new(), writes: 0 };
    let got = files(&mut to);
    out.push_str(&format!("{} {:?} {}\n", show(got), to.out, to.writes));
    out
}
