// A counter that is given, or else the one `self` holds: a copy of it would not count for its owner.
//@ gap: a struct with a cell, an atomic or a lock chosen between one that is lent and one unwrapped
use std::cell::Cell;

struct Counter { seen: Cell<u32>, name: String }

struct Reader { counter: Option<Counter>, at: usize }

impl Reader {
    fn read(&mut self, given: Option<&Counter>) -> usize {
        let counter = match given {
            Some(c) => c,
            None => self.counter.as_ref().unwrap(),
        };
        counter.seen.set(counter.seen.get() + 1);
        self.at += 1;
        counter.name.len() + self.at + counter.seen.get() as usize
    }
}

fn main() {
    let given = Counter { seen: Cell::new(0), name: "given".to_string() };
    let mut r = Reader { counter: Some(Counter { seen: Cell::new(5), name: "own".to_string() }), at: 0 };
    println!("{} {}", r.read(Some(&given)), given.seen.get());
    println!("{}", r.read(None));
}
