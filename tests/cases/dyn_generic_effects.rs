// A method that needs effects, called on a `dyn` that holds a generic type's implementation.
use std::sync::atomic::{AtomicU64, Ordering};

static CALLS: AtomicU64 = AtomicU64::new(0);

trait Count {
    fn count(&self, by: u64) -> u64;
}

trait Value {
    fn value(&self) -> u64;
}

impl Value for u32 {
    fn value(&self) -> u64 {
        u64::from(*self)
    }
}

impl Value for u8 {
    fn value(&self) -> u64 {
        u64::from(*self) + 100
    }
}

struct Fixed;

struct Wrap<T> {
    held: T,
}

impl Count for Fixed {
    fn count(&self, by: u64) -> u64 {
        CALLS.fetch_add(by, Ordering::SeqCst) + by
    }
}

impl<T: Value> Count for Wrap<T> {
    fn count(&self, by: u64) -> u64 {
        CALLS.fetch_add(by * 10, Ordering::SeqCst) + self.held.value()
    }
}

fn main() {
    let all: Vec<Box<dyn Count>> = vec![Box::new(Fixed), Box::new(Wrap { held: 3u32 }), Box::new(Wrap { held: 4u8 })];
    for one in &all {
        println!("{}", one.count(2));
    }
    println!("{}", CALLS.load(Ordering::SeqCst));
}
