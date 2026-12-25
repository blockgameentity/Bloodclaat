// A generic function given a type that keeps a `Cell` or an atomic in place.
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};

struct Parser {
    pos: Cell<u32>,
    seen: AtomicU32,
}

struct Over<P> {
    parser: P,
    step: u32,
}

impl<P: std::borrow::Borrow<Parser>> Over<P> {
    fn new(parser: P, step: u32) -> Over<P> {
        Over { parser, step }
    }

    fn bump(&self) -> u32 {
        self.parser.borrow().pos.set(self.parser.borrow().pos.get() + self.step);
        self.parser.borrow().seen.fetch_add(1, Ordering::SeqCst);
        self.parser.borrow().pos.get()
    }
}


fn main() {
    let owned = Parser { pos: Cell::new(1), seen: AtomicU32::new(0) };
    let by_ref = Over::new(&owned, 2);
    println!("{} {}", by_ref.bump(), by_ref.bump());
    println!("{} {}", owned.pos.get(), owned.seen.load(Ordering::SeqCst));
    let by_value = Over::new(owned, 3);
    println!("{}", by_value.bump());
    let back = by_value.parser;
    back.pos.set(back.pos.get() + 1);
    println!("{} {}", back.pos.get(), back.seen.load(Ordering::SeqCst));
    let mut list = Vec::new();
    list.push(back);
    let list = list;
    println!("{} {}", list.len(), list[0].pos.get());
}
