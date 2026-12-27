// A Debug that shows one part of a pair it holds by `&mut`, as futures' `NextIf` with its `(Pin<&mut Peekable<St>>, F)`.
use std::fmt;

#[derive(Debug)]
struct Peekable<St> {
    stream: St,
    peeked: Option<u8>,
}

struct NextIf<'a, St, F> {
    inner: Option<(&'a mut Peekable<St>, F)>,
}

impl<St: fmt::Debug, F> fmt::Debug for NextIf<'_, St, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NextIf").field("inner", &self.inner.as_ref().map(|(s, _f)| s)).finish()
    }
}

struct NextIfEq<'a, St, T> {
    inner: NextIf<'a, St, Same<T>>,
}

struct Same<T>(T);

impl<St: fmt::Debug, T> fmt::Debug for NextIfEq<'_, St, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NextIfEq").field("inner", &self.inner.inner.as_ref().map(|(s, _f)| s)).finish()
    }
}

fn main() {
    let mut p = Peekable { stream: "text", peeked: Some(3) };
    let first = NextIf { inner: Some((&mut p, 5u8)) };
    println!("{:?}", first);
    let same = NextIfEq { inner: NextIf { inner: Some((&mut p, Same(4u64))) } };
    println!("{:?} {}", same, Same(4u64).0);
    let none: NextIf<&str, u8> = NextIf { inner: None };
    println!("{:?}", none);
}
