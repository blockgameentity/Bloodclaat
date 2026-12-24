// An array of atomics in C storage walked: each name stands for an index of it.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static HITS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn main() {
    HITS[2].fetch_add(3, Relaxed);
    for h in &HITS {
        h.fetch_add(1, Relaxed);
    }
    let total: u64 = HITS.iter().map(|h| h.load(Relaxed)).sum();
    let all: Vec<u64> = HITS.iter().map(|h| h.load(Relaxed)).collect();
    for (i, h) in HITS.iter().enumerate() {
        println!("{i} {}", h.load(Relaxed));
    }
    println!("{total} {all:?} {}", HITS.iter().any(|h| h.load(Relaxed) > 3));
}
