//! An enum over a parameter that keeps a `&'static` one, given what a copy would split.
//@ gap: a `&'static` of a parameter given what changes through it
use std::sync::atomic::{AtomicU32, Ordering};

enum Owner<A: 'static> {
    Own(Box<A>),
    Static(&'static A),
}

static COUNT: AtomicU32 = AtomicU32::new(3);

fn bump(o: Owner<AtomicU32>) -> u32 {
    match o {
        Owner::Own(c) => c.fetch_add(1, Ordering::Relaxed),
        Owner::Static(c) => c.fetch_add(2, Ordering::Relaxed),
    }
}

fn main() {
    println!("{}", bump(Owner::Static(&COUNT)));
    println!("{}", bump(Owner::Own(Box::new(AtomicU32::new(5)))));
    println!("{}", COUNT.load(Ordering::Relaxed));
}
