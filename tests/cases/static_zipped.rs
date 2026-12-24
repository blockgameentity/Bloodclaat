// A static with atomics walked in step with a list, on either side of `zip`.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Watch {
    hits: AtomicU64,
    left: AtomicU64,
}

static WATCHES: [Watch; 3] = [const { Watch { hits: AtomicU64::new(0), left: AtomicU64::new(0) } }; 3];

struct Counts([AtomicU64; 4]);
static COUNTS: Counts = Counts([const { AtomicU64::new(0) }; 4]);

const NAMES: [&str; 4] = ["one", "two", "three", "four"];

fn set(specs: &[u64]) {
    for (watch, spec) in WATCHES.iter().zip(specs) {
        watch.hits.store(*spec, Relaxed);
    }
}

fn told() -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for (n, v) in NAMES.iter().zip(&COUNTS.0) {
        out.push((format!("counts.{n}"), v.load(Relaxed)));
    }
    for (name, w) in NAMES.iter().zip(&WATCHES) {
        out.push((format!("watch.{name}"), w.hits.load(Relaxed) + w.left.load(Relaxed)));
    }
    out
}

fn main() {
    set(&[4, 5]);
    COUNTS.0[2].fetch_add(9, Relaxed);
    println!("{:?}", told());
    set(&[1, 2, 3, 4, 5]);
    println!("{:?}", told());
}
