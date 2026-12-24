// Receivers that keep a `&mut dyn` of another, two around a third that collects: what is written
// through all of them reaches the collector.
trait Receiver {
    fn open(&mut self, at: u32);
    fn close(&mut self, at: u32) -> bool;
}

struct Collect {
    seen: Vec<u32>,
}

impl Receiver for Collect {
    fn open(&mut self, at: u32) {
        self.seen.push(at);
    }
    fn close(&mut self, at: u32) -> bool {
        self.seen.push(at + 1000);
        true
    }
}

struct Limit<'r> {
    receiver: &'r mut dyn Receiver,
    depth: u32,
}

impl Receiver for Limit<'_> {
    fn open(&mut self, at: u32) {
        self.depth += 1;
        if self.depth < 3 {
            self.receiver.open(at + 1);
        }
    }
    fn close(&mut self, at: u32) -> bool {
        self.depth -= 1;
        self.receiver.close(at)
    }
}

fn drive(receiver: &mut dyn Receiver) {
    receiver.open(1);
    receiver.open(2);
    receiver.open(3);
    println!("{}", receiver.close(4));
}

fn main() {
    let mut collect = Collect { seen: Vec::new() };
    let mut inner = Limit { receiver: &mut collect, depth: 0 };
    let mut outer = Limit { receiver: &mut inner, depth: 0 };
    drive(&mut outer);
    let first = outer.depth;
    println!("{}", first);
    let second = inner.depth;
    println!("{}", second);
    let seen = collect.seen.len();
    println!("{} {:?}", seen, collect.seen);
}
