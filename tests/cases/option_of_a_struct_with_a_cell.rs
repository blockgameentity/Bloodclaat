// A counter in an `Option` field, reached by matching a reference to it: what is counted is the owner's.
use std::cell::Cell;

struct Counter { seen: Cell<u32>, name: String }

impl Counter {
    fn count(&self, by: u32) -> u32 {
        self.seen.set(self.seen.get() + by);
        self.seen.get()
    }
}

struct Reader { counter: Option<Counter>, at: usize }

fn twice(c: &Counter) -> usize {
    c.count(10);
    c.count(10);
    c.name.len()
}

impl Reader {
    fn seen(&self) -> u32 {
        match &self.counter {
            Some(c) => c.seen.get(),
            None => 0,
        }
    }

    fn read(&mut self, by: u32) -> Result<usize, String> {
        if let Some(c) = &self.counter {
            if by == 0 { return Err(format!("{} was asked for nothing at {}", c.name, c.seen.get())); }
            c.count(by);
        } else {
            self.at += 100;
        }
        self.at += 1;
        Ok(self.at)
    }

    fn pass(&self) -> usize {
        let more = match self.counter {
            Some(ref c) => twice(c),
            None => return 7,
        };
        more + self.counter.as_ref().unwrap().name.len() + self.counter.as_ref().expect("a counter").seen.get() as usize
    }
}

fn main() {
    let mut r = Reader { counter: Some(Counter { seen: Cell::new(5), name: "own".to_string() }), at: 0 };
    println!("{:?} {}", r.read(3), r.seen());
    println!("{:?} {}", r.read(0), r.seen());
    println!("{} {}", r.pass(), r.seen());
    let mut none = Reader { counter: None, at: 0 };
    println!("{:?} {} {}", none.read(3), none.seen(), none.pass());
}
