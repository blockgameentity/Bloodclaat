//! A generic writer of the program made into `&mut dyn Write` where it was just built, as clap
//! wraps a stream in anstream's `AutoStream`, and a program that names `dyn Write` but makes none.
use std::io::{self, Write};

struct Marked<S: Write> {
    inner: S,
    count: usize,
}

impl<S: Write> Write for Marked<S> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.count += 1;
        self.inner.write_all(b">")?;
        self.inner.write_all(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

fn say(out: &mut dyn Write, text: &str) -> io::Result<()> {
    out.write_all(text.as_bytes())
}

fn print(err: bool) -> io::Result<()> {
    let mut stdout;
    let mut stderr;
    let writer: &mut dyn Write = if err {
        stderr = Marked { inner: io::stderr().lock(), count: 0 };
        &mut stderr
    } else {
        stdout = Marked { inner: io::stdout().lock(), count: 0 };
        &mut stdout
    };
    say(writer, "said\n")
}

pub fn run() -> String {
    format!("{} {}", print(false).is_ok(), print(true).is_ok())
}
