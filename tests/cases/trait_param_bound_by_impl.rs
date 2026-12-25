//! A generic function over a trait with a parameter, copied because the implementation has effects:
//! the implementation that the given type picks says what the parameter is.
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

trait Ops<T: Copy> {
    fn mul(&mut self, a: T, k: u32) -> T;
    fn xor(&mut self, a: T, b: T) -> T;
}

#[derive(Debug, Clone, Copy)]
struct Id(u32);

#[derive(Clone)]
struct Ids {
    made: Arc<AtomicU32>,
}

impl Ops<Id> for Ids {
    fn mul(&mut self, a: Id, k: u32) -> Id {
        self.made.fetch_add(1, Ordering::SeqCst);
        Id(a.0.wrapping_mul(k))
    }
    fn xor(&mut self, a: Id, b: Id) -> Id {
        self.made.fetch_add(1, Ordering::SeqCst);
        Id(a.0 ^ b.0)
    }
}

struct Host {
    steps: Arc<AtomicU32>,
}

impl Ops<u32> for Host {
    fn mul(&mut self, a: u32, k: u32) -> u32 {
        self.steps.fetch_add(1, Ordering::SeqCst);
        a.wrapping_mul(k)
    }
    fn xor(&mut self, a: u32, b: u32) -> u32 {
        a ^ b
    }
}

impl Ops<u64> for Host {
    fn mul(&mut self, a: u64, k: u32) -> u64 {
        self.steps.fetch_add(100, Ordering::SeqCst);
        a.wrapping_mul(k as u64)
    }
    fn xor(&mut self, a: u64, b: u64) -> u64 {
        a.wrapping_add(b)
    }
}

fn hash_with<T: Copy>(ops: &mut impl Ops<T>, w: [T; 3]) -> T {
    let h = ops.mul(w[0], 0x9E37_79B1);
    let h = ops.xor(h, w[1]);
    let h = ops.mul(h, 0x85EB_CA6B);
    ops.xor(h, w[2])
}

trait Sink<C: Clone> {
    fn put(&self, c: C) -> u32;
}

struct Mover {
    count: Arc<AtomicU32>,
}

impl Sink<Arc<String>> for Mover {
    fn put(&self, c: Arc<String>) -> u32 {
        self.count.fetch_add(c.len() as u32, Ordering::SeqCst)
    }
}

struct Book<C> {
    held: Vec<C>,
}

fn demote<C: Clone, M: Sink<C>>(book: &mut Book<C>, m: &M) -> u32 {
    let mut last = 0;
    while let Some(c) = book.held.pop() {
        last = m.put(c);
    }
    last
}

fn main() {
    let mut ids = Ids { made: Arc::new(AtomicU32::new(0)) };
    let got = hash_with(&mut ids, [Id(1), Id(2), Id(3)]);
    println!("{got:?} {}", ids.made.load(Ordering::SeqCst));
    let mut host = Host { steps: Arc::new(AtomicU32::new(0)) };
    println!("{} {}", hash_with(&mut host, [1u32, 2, 3]), host.steps.load(Ordering::SeqCst));
    println!("{} {}", hash_with(&mut host, [1u64, 2, 3]), host.steps.load(Ordering::SeqCst));
    let m = Mover { count: Arc::new(AtomicU32::new(0)) };
    let mut book = Book { held: vec![Arc::new(String::from("ab")), Arc::new(String::from("cde"))] };
    println!("{} {} {}", demote(&mut book, &m), m.count.load(Ordering::SeqCst), book.held.len());
}
