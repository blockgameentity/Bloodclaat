//! An atomic field of a static that `Sites` holds has no address: what lends it is a gap, never a
//! function that counts on a copy.
//@ gap: a reference to an atomic field of a static that `Sites` holds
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
    println!("{}", C.made.load(Ordering::Relaxed));
}
