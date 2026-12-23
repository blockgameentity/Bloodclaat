//! A generic function that ends values of its parameter is copied for a type with drop work, and
//! the copy ends them where Rust does. A type without drop work keeps the generic function.
struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

fn last<T>(a: T, b: T) -> u32 {
    let _keep = a;
    println!("in last");
    let n = 2;
    drop_one(b);
    println!("after one");
    n
}

fn drop_one<T>(_x: T) {
    println!("in drop_one");
}

fn count<T, U>(items: Vec<T>, other: U) -> (usize, U) {
    let n = items.len();
    println!("counted {n}");
    (n, other)
}

fn early<T>(x: T, stop: bool) -> u32 {
    if stop {
        println!("stop");
        return 1;
    }
    println!("go");
    drop(x);
    println!("went");
    2
}

struct Holder<T> {
    held: Vec<T>,
}

impl<T> Holder<T> {
    fn empty(&mut self) {
        self.held = Vec::new();
        println!("emptied");
    }
}

pub fn run() -> String {
    let a = last(Loud { id: 1 }, Loud { id: 2 });
    let plain = last(1u32, 2u32);
    println!("-");
    let (b, other) = count(vec![Loud { id: 3 }, Loud { id: 4 }], Loud { id: 5 });
    println!("held {}", other.id);
    let (c, n) = count(vec![1u32, 2], 9u32);
    println!("-");
    let d = early(Loud { id: 6 }, true) + early(Loud { id: 7 }, false) + early(8u32, false);
    println!("-");
    let mut h = Holder { held: vec![Loud { id: 9 }, Loud { id: 10 }] };
    h.empty();
    println!("end");
    format!("{a} {plain} {b} {c} {n} {d} {}\n", h.held.len())
}
