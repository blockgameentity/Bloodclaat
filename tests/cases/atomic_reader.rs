//! A closure that only loads the atomic it is handed, handed an atomic field.
use std::sync::atomic::{AtomicU64, Ordering};

struct Counts {
    hits: AtomicU64,
    misses: AtomicU64,
}

impl Counts {
    fn summary(&self) -> String {
        let g = |a: &AtomicU64| a.load(Ordering::Relaxed);
        format!("{} {}", g(&self.hits), g(&self.misses))
    }

    fn counters(&self) -> Vec<(&'static str, u64)> {
        let t = |a: &AtomicU64| a.load(Ordering::Relaxed);
        vec![("hits", t(&self.hits)), ("misses", t(&self.misses))]
    }
}

pub fn run() -> String {
    let c = Counts { hits: AtomicU64::new(0), misses: AtomicU64::new(3) };
    let before = c.summary();
    c.hits.fetch_add(5, Ordering::Relaxed);
    format!("{before}\n{}\n{:?}\n", c.summary(), c.counters())
}
