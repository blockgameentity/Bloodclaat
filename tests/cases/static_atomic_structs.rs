// Statics that are structs of atomics: counters with methods, and a wrapper around one atomic.

use std::sync::atomic::{AtomicU64, Ordering};

#[repr(align(64))]
struct Aligned(AtomicU64);

impl Aligned {
    const fn new(v: u64) -> Self {
        Self(AtomicU64::new(v))
    }
}

struct Gauge {
    now: AtomicU64,
    max: AtomicU64,
}

impl Gauge {
    const fn new() -> Gauge {
        Gauge { now: AtomicU64::new(0), max: AtomicU64::new(0) }
    }

    fn add(&self, n: u64) {
        let now = self.now.fetch_add(n, Ordering::Relaxed) + n;
        self.max.fetch_max(now, Ordering::Relaxed);
    }

    fn read(&self) -> (u64, u64) {
        (self.now.load(Ordering::Relaxed), self.max.load(Ordering::Relaxed))
    }
}

static DONE: Aligned = Aligned::new(5);
static FAILED: Aligned = Aligned::new(0);
static BYTES: Gauge = Gauge::new();

fn main() {
    let total = DONE.0.fetch_add(1, Ordering::Relaxed) + 1;
    FAILED.0.store(9, Ordering::Relaxed);
    BYTES.add(3);
    BYTES.add(4);
    println!("{total} {} {}", DONE.0.load(Ordering::Relaxed), FAILED.0.load(Ordering::Relaxed));
    println!("{:?} {}", BYTES.read(), BYTES.now.load(Ordering::Relaxed));
}
