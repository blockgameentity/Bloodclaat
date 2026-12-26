// `&mut self.raw.as_locked()` given as `&mut dyn Write`, where the writer is a handle.
use std::io::Write;

trait AsLocked {
    type Write<'w>: Write + 'w
    where
        Self: 'w;

    fn as_locked(&mut self) -> Self::Write<'_>;
}

impl AsLocked for std::io::StdoutLock<'static> {
    type Write<'w> = &'w mut Self;

    fn as_locked(&mut self) -> Self::Write<'_> {
        self
    }
}

struct Upper<S> {
    raw: S,
    seen: usize,
}

fn write_upper(raw: &mut dyn Write, seen: &mut usize, buf: &[u8]) -> std::io::Result<()> {
    for b in buf {
        *seen += 1;
        raw.write_all(&[b.to_ascii_uppercase()])?;
    }
    Ok(())
}

impl<S: AsLocked + Write> Write for Upper<S> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.write_all(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.raw.as_locked().flush()
    }

    fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
        write_upper(&mut self.raw.as_locked(), &mut self.seen, buf)
    }
}

pub fn run() -> String {
    let mut upper = Upper { raw: std::io::stdout().lock(), seen: 0 };
    upper.write_all(b"one two three\n").unwrap();
    let n = upper.write(b"four\n").unwrap();
    upper.flush().unwrap();
    format!("{} {n}", upper.seen)
}
