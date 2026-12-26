//! `Debug` handed to a field whose type the `where` clause bounds, not its parameter, as futures'
//! delegating types write it, and of a struct that holds a `&mut` to a parameter.
use std::fmt;

#[derive(Debug)]
enum Inner<A> {
    First { f: A },
    Empty,
}

struct Outer<A> {
    inner: Inner<A>,
}

impl<A> fmt::Debug for Outer<A>
where
    Inner<A>: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}

#[derive(Debug)]
struct Close<'a, W: ?Sized> {
    writer: &'a mut W,
}

#[derive(Debug, Clone)]
struct Sink {
    at: u32,
}

pub fn run() -> String {
    let full = Outer { inner: Inner::First { f: 7u32 } };
    let empty: Outer<u32> = Outer { inner: Inner::Empty };
    let mut sink = Sink { at: 1 };
    sink.at += 1;
    let close = Close { writer: &mut sink };
    let shown = format!("{close:?} {close:#?}");
    format!("{full:?} {empty:?} {shown} {}", sink.at)
}
