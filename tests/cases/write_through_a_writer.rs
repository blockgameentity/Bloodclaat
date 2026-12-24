use std::fs::File;
use std::io::{self, BufWriter, Write};

struct Counted<W> {
    inner: W,
    written: u64,
}

impl<W: Write> Write for Counted<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let written = self.inner.write(buf)?;
        self.written += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

struct Halves(Vec<u8>);

impl Write for Halves {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let take = buf.len().div_ceil(2);
        self.0.extend_from_slice(&buf[..take]);
        Ok(take)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() {
    let path = std::env::temp_dir().join(format!("bc_through_{}", std::process::id()));
    let mut file = Counted { inner: BufWriter::new(File::create(&path).unwrap()), written: 0 };
    file.write(b"first ").unwrap();
    let n = file.write(b"second").unwrap();
    file.flush().unwrap();
    println!("{n} {} {}", file.written, std::fs::read_to_string(&path).unwrap());
    let mut halves = Counted { inner: Halves(Vec::new()), written: 0 };
    halves.write(b"abcdefgh").unwrap();
    let n = halves.write(b"ijkl").unwrap();
    halves.flush().unwrap();
    println!("{n} {} {}", halves.written, String::from_utf8_lossy(&halves.inner.0));
    let mut out = Counted { inner: io::stdout(), written: 0 };
    out.write(b"out\n").unwrap();
    out.flush().unwrap();
    let mut outer = Outer { under: Counted { inner: Halves(Vec::new()), written: 0 } };
    let n = outer.write(b"outer!").unwrap();
    outer.flush().unwrap();
    println!("{n} {}", outer.under.written);
    std::fs::remove_file(&path).unwrap();
}
struct Outer<W> {
    under: Counted<W>,
}

impl<W: Write> Write for Outer<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.under.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.under.flush()
    }
}
