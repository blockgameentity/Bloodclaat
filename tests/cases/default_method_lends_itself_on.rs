//! A default method that hands its `&mut self` on in a struct that reads through it, as `Buf::copy_to_bytes` of
//! `bytes`: what is read there is gone from the value itself. One of the types is a `&[u8]`.
//! Blood lends no `&mut` into a struct, so `copied` is a named gap: read from a copy, the value itself would lose nothing.
//@ gap: a `&mut` handed on by value to a method that keeps it
pub trait Source {
    fn left(&self) -> usize;
    fn next(&mut self) -> u8;

    fn up_to(self, limit: usize) -> UpTo<Self>
    where
        Self: Sized,
    {
        UpTo { inner: self, limit }
    }

    fn has_left(&self) -> bool {
        self.left() > 0
    }

    fn copied(&mut self, n: usize) -> Vec<u8> {
        if self.left() < n {
            panic!("{} asked, {} there", n, self.left());
        }
        let mut out = Vec::new();
        put(&mut out, self.up_to(n));
        out
    }
}

pub struct UpTo<T> {
    inner: T,
    limit: usize,
}

impl<T: Source> Source for UpTo<T> {
    fn left(&self) -> usize {
        self.inner.left().min(self.limit)
    }
    fn next(&mut self) -> u8 {
        self.limit -= 1;
        self.inner.next()
    }
}

impl<T: Source + ?Sized> Source for &mut T {
    fn left(&self) -> usize {
        (**self).left()
    }
    fn next(&mut self) -> u8 {
        (**self).next()
    }
}

impl Source for &[u8] {
    fn left(&self) -> usize {
        self.len()
    }
    fn next(&mut self) -> u8 {
        let first = self[0];
        *self = &self[1..];
        first
    }
}

pub struct Counter {
    at: u8,
    end: u8,
}

impl Source for Counter {
    fn left(&self) -> usize {
        (self.end - self.at) as usize
    }
    fn next(&mut self) -> u8 {
        self.at += 1;
        self.at
    }
}

pub struct Kept<B> {
    inner: B,
    seen: usize,
}

impl<B: Source> Source for Kept<B> {
    fn left(&self) -> usize {
        self.inner.left()
    }
    fn next(&mut self) -> u8 {
        self.seen += 1;
        self.inner.next()
    }
}

fn put<T: Source>(out: &mut Vec<u8>, mut from: T) {
    while from.has_left() {
        out.push(from.next());
    }
}

fn main() {
    let mut counter = Counter { at: 0, end: 5 };
    println!("{:?} {}", counter.copied(2), counter.left());
    let mut kept = Kept { inner: Counter { at: 0, end: 9 }, seen: 0 };
    println!("{:?} {} {}", kept.copied(4), kept.left(), kept.seen);
}
