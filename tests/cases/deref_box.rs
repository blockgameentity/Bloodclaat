//! `Box` is the value it owns, and a user `Deref` reads and writes the field it names.
use std::ops::{Deref, DerefMut};

struct Meters(u32);

impl Deref for Meters {
    type Target = u32;
    fn deref(&self) -> &u32 {
        &self.0
    }
}

struct Stack {
    items: Vec<u32>,
    pops: u32,
}

impl Deref for Stack {
    type Target = Vec<u32>;
    fn deref(&self) -> &Vec<u32> {
        &self.items
    }
}

impl DerefMut for Stack {
    fn deref_mut(&mut self) -> &mut Vec<u32> {
        &mut self.items
    }
}

struct Outer {
    inner: Stack,
}

impl Deref for Outer {
    type Target = Stack;
    fn deref(&self) -> &Stack {
        &self.inner
    }
}

impl DerefMut for Outer {
    fn deref_mut(&mut self) -> &mut Stack {
        &mut self.inner
    }
}

#[derive(Clone)]
struct Point {
    x: u32,
}

enum List {
    Cons(u32, Box<List>),
    Nil,
}

fn total(l: &List) -> u32 {
    match l {
        List::Cons(n, rest) => *n + total(rest),
        List::Nil => 0,
    }
}

fn boxed(x: u32) -> Box<Point> {
    Box::new(Point { x })
}

pub fn run() -> String {
    let m = Meters(41);
    let mut o = Outer { inner: Stack { items: Vec::new(), pops: 0 } };
    o.push(3);
    o.push(4);
    o.pops += 1;
    let mut p = boxed(7);
    p.x += 1;
    let q = p.clone();
    p.x += 1;
    let l = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    let mut n = Box::new(5u32);
    *n += 1;
    format!("{} {} {} {} {} {} {} {}\n", *m + 1, o.len(), o[1], o.pops, p.x, q.x, total(&l), *n)
}
