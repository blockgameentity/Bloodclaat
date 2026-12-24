// Receivers that each write through a `&mut dyn` to the one before, the outer lent under another name,
// and the list read once they are done.

#[derive(Debug)]
struct Item(u32);

trait Sink {
    fn put(&mut self, n: u32);
}

impl Sink for Vec<Item> {
    fn put(&mut self, n: u32) {
        self.push(Item(n));
    }
}

struct Spaced<'r> {
    to: &'r mut dyn Sink,
}

impl Sink for Spaced<'_> {
    fn put(&mut self, n: u32) {
        self.to.put(n * 10);
    }
}

struct Guard<'r> {
    to: &'r mut dyn Sink,
    depth: u32,
}

impl Sink for Guard<'_> {
    fn put(&mut self, n: u32) {
        self.depth += 1;
        self.to.put(n + self.depth);
    }
}

fn drive(to: &mut dyn Sink) {
    to.put(1);
    to.put(2);
}

pub fn run() -> String {
    let mut events = Vec::with_capacity(4);
    let mut receiver = Spaced { to: &mut events };
    let mut receiver = Guard { to: &mut receiver, depth: 0 };
    let receiver = &mut receiver;
    drive(receiver);
    let n = events.len();
    format!("{n} {events:?}")
}
