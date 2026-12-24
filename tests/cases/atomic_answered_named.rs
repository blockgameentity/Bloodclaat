//! A named function handed on where a borrowed atomic is answered is reported: what such a
//! function answers is a field's cell, which the named one does not give.
//@ gap: a function that answers a borrowed atomic
use std::sync::atomic::{AtomicU64, Ordering};

struct Stats {
    hits: AtomicU64,
}

fn hits(s: &Stats) -> &AtomicU64 {
    &s.hits
}

fn load(s: &Stats, f: fn(&Stats) -> &AtomicU64) -> u64 {
    f(s).load(Ordering::Relaxed)
}

pub fn run() -> String {
    let stats = Stats { hits: AtomicU64::new(2) };
    format!("{}\n", load(&stats, hits))
}
