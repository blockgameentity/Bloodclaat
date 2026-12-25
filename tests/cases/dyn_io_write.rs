//! Text written through `&mut dyn Write`, to whichever writer a `match` picks as clap's
//! `Colorizer::print` does, to a `Vec` read afterwards, and to a writer of the program that fails.
use std::io::{self, Write};

#[derive(Clone, Copy)]
enum Stream {
    Out,
    Err,
}

struct Text(String);

impl Text {
    fn write_to(&self, buffer: &mut dyn Write) -> io::Result<()> {
        buffer.write_all(self.0.as_bytes())?;
        Ok(())
    }
}

struct Short {
    left: usize,
    kept: Vec<u8>,
}

impl Write for Short {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.left == 0 {
            return Err(io::Error::new(io::ErrorKind::Other, "full"));
        }
        let n = buf.len().min(self.left);
        self.left -= n;
        self.kept.extend_from_slice(&buf[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn numbered(out: &mut dyn Write, n: u32) -> io::Result<()> {
    write!(out, "n={n};")?;
    out.flush()
}

fn print(stream: Stream, text: &Text) -> io::Result<()> {
    let mut stdout;
    let mut stderr;
    let writer: &mut dyn Write = match stream {
        Stream::Err => {
            stderr = io::stderr().lock();
            &mut stderr
        }
        Stream::Out => {
            stdout = io::stdout().lock();
            &mut stdout
        }
    };
    text.write_to(writer)
}

pub fn run() -> String {
    let mut kept: Vec<u8> = Vec::new();
    Text("kept ".to_string()).write_to(&mut kept).unwrap();
    numbered(&mut kept, 7).unwrap();
    let mut short = Short { left: 7, kept: Vec::new() };
    let first = Text("abcde".to_string()).write_to(&mut short).is_ok();
    let second = numbered(&mut short, 1234).map_err(|e| e.to_string());
    let out = print(Stream::Out, &Text("out\n".to_string())).is_ok();
    let err = print(Stream::Err, &Text("err\n".to_string())).is_ok();
    format!(
        "{} {first} {second:?} {} {} {out} {err}",
        String::from_utf8_lossy(&kept),
        String::from_utf8_lossy(&short.kept),
        short.left
    )
}
