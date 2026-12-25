//! A `Display` that walks an iterator its own method makes with `from_fn`, whose closure changes
//! what it captures, while what it prints has effects: the closure is written with the function.
use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[derive(Clone)]
struct Error {
    inner: Option<Arc<Inner>>,
}

struct Inner {
    kind: u32,
    shown: AtomicU32,
    cause: Option<Error>,
}

impl Error {
    fn chain(&self) -> impl Iterator<Item = &Error> {
        let mut err = self;
        std::iter::once(err).chain(std::iter::from_fn(move || {
            err = err.inner.as_ref().and_then(|inner| inner.cause.as_ref())?;
            Some(err)
        }))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut it = self.chain().peekable();
        while let Some(err) = it.next() {
            if let Some(inner) = &err.inner {
                let n = inner.shown.fetch_add(1, Ordering::SeqCst);
                write!(f, "{}#{}", inner.kind, n)?;
            }
            if it.peek().is_some() {
                f.write_str(": ")?;
            }
        }
        Ok(())
    }
}

fn main() {
    let root = Error { inner: Some(Arc::new(Inner { kind: 1, shown: AtomicU32::new(0), cause: None })) };
    let top = Error { inner: Some(Arc::new(Inner { kind: 2, shown: AtomicU32::new(0), cause: Some(root) })) };
    println!("{top}");
    println!("{}", top.to_string());
}
