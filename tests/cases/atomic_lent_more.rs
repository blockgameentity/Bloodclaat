//! An element of a static array, and a local freed where its scope ends.
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

static SLOTS: [AtomicU64; 4] = [AtomicU64::new(1), AtomicU64::new(2), AtomicU64::new(3), AtomicU64::new(4)];

fn add(c: &AtomicU64, by: u64) {
    c.fetch_add(by, Ordering::Relaxed);
}

fn next(c: &AtomicUsize) -> usize {
    c.fetch_add(1, Ordering::Relaxed)
}

fn round(i: u64) -> u64 {
    let own = AtomicU64::new(i);
    add(&own, 1);
    own.load(Ordering::Relaxed)
}

fn workers(n: usize) -> usize {
    let at = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| while next(&at) < n {});
        }
    });
    at.load(Ordering::Relaxed)
}

pub fn run() -> String {
    let mut out = String::new();
    for i in 0..4 {
        add(&SLOTS[i], 10 * i as u64);
    }
    out += &format!("{}\n", SLOTS.iter().map(|s| s.load(Ordering::Relaxed)).sum::<u64>());
    let mut sum = 0;
    for i in 0..100000 {
        sum += round(i);
    }
    out += &format!("{sum} {}\n", workers(1000));
    out
}
