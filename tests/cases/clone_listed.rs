use std::marker::PhantomData;

struct Iter<'a, K> {
    inner: std::slice::Iter<'a, K>,
    marker: PhantomData<K>,
}

impl<K> Clone for Iter<'_, K> {
    fn clone(&self) -> Self {
        Iter { inner: self.inner.clone(), marker: PhantomData }
    }
}

#[derive(Default)]
struct Mark;

struct Error {
    src: Vec<u8>,
    dst: Mark,
}

impl Clone for Error {
    fn clone(&self) -> Self {
        Error { src: self.src.clone(), dst: Mark::default() }
    }
}

#[derive(Clone, Copy)]
struct Id(u32);

struct Keys {
    list: Vec<Id>,
    at: usize,
}

impl Clone for Keys {
    fn clone(&self) -> Self {
        Self { list: self.list.to_vec(), at: self.at }
    }
}

pub fn run() -> String {
    let data = vec![1, 2, 3];
    let mut a = Iter { inner: data.iter(), marker: PhantomData };
    a.inner.next();
    let b = a.clone();
    let e = Error { src: vec![4], dst: Mark };
    let f = e.clone();
    let _ = f.dst;
    let k = Keys { list: vec![Id(7)], at: 1 };
    let l = k.clone();
    format!("{} {} {:?} {} {}", b.inner.count(), a.inner.count(), f.src, l.list[0].0, l.at)
}

fn main() {
    print!("{}", run());
}
