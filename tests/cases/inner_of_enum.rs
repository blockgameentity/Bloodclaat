//! A view a method of a pattern binding answers, as anstream's `AutoStream::as_inner`: a gap.
struct Strip<S> {
//@ gap: a reference answered through a method of a pattern binding
    raw: S,
}

impl<S> Strip<S> {
    fn as_inner(&self) -> &S {
        &self.raw
    }
}

enum Inner<S> {
    Pass(S),
    Strip(Strip<S>),
}

struct Auto<S> {
    inner: Inner<S>,
}

impl<S: std::fmt::Display> Auto<S> {
    fn as_inner(&self) -> &S {
        match &self.inner {
            Inner::Pass(w) => w,
            Inner::Strip(w) => w.as_inner(),
        }
    }
}

pub fn run() -> String {
    let a = Auto { inner: Inner::Pass("p".to_string()) };
    let b = Auto { inner: Inner::Strip(Strip { raw: "s".to_string() }) };
    format!("{}{}", a.as_inner(), b.as_inner())
}
