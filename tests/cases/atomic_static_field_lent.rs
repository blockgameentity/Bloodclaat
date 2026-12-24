//! A struct static one of whose atomic fields is handed to a function: its atomics are cells, so
//! the function counts on the static and not on a copy, while what else it holds stays in place.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Line(AtomicU64);

struct Counters {
    made: AtomicU64,
    waits: AtomicU64,
    spread: [Line; 4],
}

const ZERO: AtomicU64 = AtomicU64::new(0);
static C: Counters = Counters { made: ZERO, waits: AtomicU64::new(7), spread: [const { Line(AtomicU64::new(0)) }; 4] };

fn count(n: &AtomicU64, by: &AtomicU64) {
    n.fetch_add(1, Relaxed);
    by.fetch_add(10, Relaxed);
}

fn main() {
    count(&C.made, &C.waits);
    C.made.fetch_add(100, Relaxed);
    C.spread[2].0.fetch_add(3, Relaxed);
    count(&C.waits, &C.made);
    println!("{} {}", C.made.load(Relaxed), C.waits.load(Relaxed));
    println!("{}", C.spread.iter().map(|l| l.0.load(Relaxed)).sum::<u64>());
}
