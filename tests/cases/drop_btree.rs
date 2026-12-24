use std::collections::BTreeMap;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Book {
    held: BTreeMap<(u64, u64), Noisy>,
}

fn scope() {
    let mut t: BTreeMap<u32, Noisy> = BTreeMap::new();
    for k in [5u32, 1, 9, 3] {
        t.insert(k, Noisy(k));
    }
    println!("held {}", t.len());
}

fn main() {
    scope();
    println!("-");
    let mut b = Book { held: BTreeMap::new() };
    b.held.insert((2, 0), Noisy(20));
    b.held.insert((1, 7), Noisy(17));
    println!("book {}", b.held.len());
}
