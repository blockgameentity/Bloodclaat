// A generic function that takes a function pointer, given functions that need services.
use std::sync::atomic::{AtomicU64, Ordering};

static CALLS: AtomicU64 = AtomicU64::new(0);

struct Buffer {
    at: u64,
}

impl Buffer {
    fn call<T>(&self, read: fn(&Buffer) -> Option<T>) -> Option<T> {
        read(self)
    }

    fn twice<T>(&self, read: fn(&Buffer) -> Option<T>) -> (Option<T>, Option<T>) {
        (self.call(read), self.call(read))
    }
}

fn number(b: &Buffer) -> Option<u64> {
    CALLS.fetch_add(1, Ordering::SeqCst);
    Some(b.at)
}

fn word(b: &Buffer) -> Option<String> {
    CALLS.fetch_add(10, Ordering::SeqCst);
    Some(format!("w{}", b.at))
}

pub fn run() -> String {
    let b = Buffer { at: 3 };
    let n = b.twice(number);
    let w = b.call(word);
    format!("{n:?} {w:?} {}", CALLS.load(Ordering::SeqCst))
}
