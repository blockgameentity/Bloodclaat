// `Default` written for a type whose argument, left to its default, is a function pointer type, as
// tracing-subscriber's `SubscriberBuilder` and `Layer`.
use std::io::{self, Write};

struct Full;

struct Format<F = Full> {
    format: F,
    level: bool,
}

impl Default for Format {
    fn default() -> Self {
        Format { format: Full, level: true }
    }
}

struct Builder<W = fn() -> io::Stdout> {
    make: W,
    format: Format,
}

impl Default for Builder {
    fn default() -> Self {
        let level = std::env::var("NO_SUCH_VARIABLE").is_err();
        Builder { make: io::stdout, format: Format { format: Full, level } }
    }
}

struct Layer<S, W = fn() -> io::Stdout> {
    make: W,
    inner: Option<S>,
}

impl<S> Default for Layer<S> {
    fn default() -> Self {
        Layer { make: io::stdout, inner: None }
    }
}

fn main() {
    let b = Builder::default();
    let mut out = (b.make)();
    writeln!(out, "builder {}", b.format.level).unwrap();
    let l: Layer<u32> = Layer::default();
    let mut out = (l.make)();
    writeln!(out, "layer {}", l.inner.is_none()).unwrap();
}
