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

/// As futures writes `InspectOk`: the parameter stands in an argument of the field's type.
struct Nested<A> {
    inner: Inner<Option<Inner<A>>>,
}

impl<A> fmt::Debug for Nested<A>
where
    Inner<Option<Inner<A>>>: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}

trait Source {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

impl Source for Sink {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.at += 1;
        Some(self.at)
    }
}

#[derive(Debug)]
struct Ahead<S, T> {
    source: S,
    item: Option<T>,
}

/// As its `Flatten`: the type of the field names what the parameter yields.
struct Peeked<S: Source> {
    inner: Ahead<S, S::Item>,
}

impl<S: Source> fmt::Debug for Peeked<S>
where
    Ahead<S, S::Item>: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}

pub fn run() -> String {
    let full = Outer { inner: Inner::First { f: 7u32 } };
    let empty: Outer<u32> = Outer { inner: Inner::Empty };
    let mut sink = Sink { at: 1 };
    sink.at += 1;
    let close = Close { writer: &mut sink };
    let shown = format!("{close:?} {close:#?}");
    let nested = Nested { inner: Inner::First { f: Some(Inner::First { f: 8u32 }) } };
    let mut source = Sink { at: 4 };
    let item = source.next();
    let peeked = Peeked { inner: Ahead { source, item } };
    format!("{full:?} {empty:?} {shown} {} {nested:?} {peeked:?}", sink.at)
}
