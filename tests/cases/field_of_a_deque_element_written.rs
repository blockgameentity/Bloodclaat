// A field of an element of a `VecDeque` written where the element is, as h2's header table links its slots.
use std::collections::VecDeque;

#[derive(Debug)]
struct Slot {
    name: String,
    next: Option<usize>,
    hits: Vec<u32>,
}

struct Table {
    slots: VecDeque<Slot>,
    inserted: usize,
}

impl Table {
    fn insert(&mut self, name: &str) {
        self.inserted = self.inserted.wrapping_add(1);
        self.slots.push_front(Slot { name: name.to_string(), next: None, hits: vec![] });
    }
    fn link(&mut self, index: usize, name: &str) -> usize {
        self.insert(name);
        let real = index.wrapping_add(self.inserted);
        if real < self.slots.len() {
            let idx = 0usize.wrapping_sub(self.inserted);
            self.slots[real].next = Some(idx);
            self.slots[real].hits.push(3);
        }
        real
    }
}

fn main() {
    let mut t = Table { slots: VecDeque::new(), inserted: 0 };
    t.insert("a");
    t.insert("b");
    println!("{}", t.link(0usize.wrapping_sub(2), "c"));
    println!("{:?}", t.slots);
    println!("{}", t.slots[1].next.is_some());
}
