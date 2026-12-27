//@ gap: what an `Option` lends that keeps a cell, taken into a closure
// What a match lends of an `Option` that holds a counter goes into a closure: a copy of it would count for itself.
use std::cell::Cell;

struct Counter { seen: Cell<u32> }

struct Reader { counter: Option<Counter> }

impl Reader {
    fn all(&self, items: &[u32]) -> u32 {
        match &self.counter {
            Some(c) => {
                items.iter().for_each(|n| c.seen.set(c.seen.get() + n));
                c.seen.get()
            }
            None => 0,
        }
    }
}

fn main() {
    let r = Reader { counter: Some(Counter { seen: Cell::new(1) }) };
    println!("{}", r.all(&[2, 3]));
}
