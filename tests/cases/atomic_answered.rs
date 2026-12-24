//! A function that answers one of several atomic fields of what it is given, handed to a closure
//! that loads it.
use std::sync::atomic::{AtomicU64, Ordering};

struct Stats {
    hits: AtomicU64,
    misses: AtomicU64,
}

fn counts(s: Option<&Stats>) -> [(&'static str, u64); 2] {
    let n = |f: fn(&Stats) -> &AtomicU64| s.map_or(0, |s| f(s).load(Ordering::Relaxed));
    [("hits", n(|s| &s.hits)), ("misses", n(|s| &s.misses))]
}

pub fn run() -> String {
    let stats = Stats { hits: AtomicU64::new(2), misses: AtomicU64::new(3) };
    stats.hits.fetch_add(5, Ordering::Relaxed);
    let pick: fn(&Stats) -> &AtomicU64 = |s| &s.misses;
    pick(&stats).fetch_add(10, Ordering::Relaxed);
    format!("{:?} {:?}\n", counts(Some(&stats)), counts(None))
}
