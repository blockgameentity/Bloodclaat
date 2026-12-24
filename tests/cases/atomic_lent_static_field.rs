//! An atomic field of a static, handed to a function: the function counts on the static, not a copy.
use std::sync::atomic::{AtomicU64, Ordering};

struct Counters {
    made: AtomicU64,
}

static C: Counters = Counters { made: AtomicU64::new(0) };

fn count(n: &AtomicU64) {
    n.fetch_add(1, Ordering::Relaxed);
}

fn main() {
    count(&C.made);
    std::thread::spawn(|| count(&C.made)).join().unwrap();
    println!("{}", C.made.load(Ordering::Relaxed));
}
