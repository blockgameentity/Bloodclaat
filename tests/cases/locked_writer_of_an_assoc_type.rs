// A stream behind a trait whose locked writer is `&mut Self` for a lock and a lock for a handle.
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

impl AsLocked for std::io::Stdout {
    type Write<'w> = std::io::StdoutLock<'w>;

    fn as_locked(&mut self) -> Self::Write<'_> {
        self.lock()
    }
}

struct Plain<S> {
    inner: Inner<S>,
}

enum Inner<S> {
    Pass(S),
    Quiet(usize),
}

impl<S: AsLocked> Write for Plain<S> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match &mut self.inner {
            Inner::Pass(w) => w.as_locked().write(buf),
            Inner::Quiet(n) => {
                *n += buf.len();
                Ok(buf.len())
            }
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match &mut self.inner {
            Inner::Pass(w) => w.as_locked().flush(),
            Inner::Quiet(_) => Ok(()),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
        match &mut self.inner {
            Inner::Pass(w) => w.as_locked().write_all(buf),
            Inner::Quiet(n) => {
                *n += buf.len();
                Ok(())
            }
        }
    }

    fn write_fmt(&mut self, args: std::fmt::Arguments<'_>) -> std::io::Result<()> {
        match &mut self.inner {
            Inner::Pass(w) => w.as_locked().write_fmt(args),
            Inner::Quiet(n) => {
                *n += 1;
                Ok(())
            }
        }
    }
}

pub fn run() -> String {
    let mut held = Plain { inner: Inner::Pass(std::io::stdout().lock()) };
    held.write_all(b"through the lock\n").unwrap();
    write!(held, "{} and {}\n", 1, 2).unwrap();
    held.flush().unwrap();
    let mut open = Plain { inner: Inner::Pass(std::io::stdout()) };
    open.write_all(b"through the handle\n").unwrap();
    open.flush().unwrap();
    let n = open.write(b"four\n").unwrap();
    let mut quiet: Plain<std::io::Stdout> = Plain { inner: Inner::Quiet(0) };
    quiet.write_all(b"unseen").unwrap();
    write!(quiet, "{n}").unwrap();
    let Inner::Quiet(seen) = quiet.inner else { return String::new() };
    format!("{n} {seen}")
}
