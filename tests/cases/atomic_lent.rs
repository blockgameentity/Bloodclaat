//! A `&AtomicX` in a signature or a field is the address of the atomic's cell, wherever the atomic is.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};

struct Stats {
    hits: AtomicU64,
    waits: AtomicU32,
}

static STATS: Stats = Stats { hits: AtomicU64::new(0), waits: AtomicU32::new(0) };
static PLAIN: AtomicU64 = AtomicU64::new(100);
static SMALL: AtomicU8 = AtomicU8::new(250);

struct Watch<'a> {
    on: &'a AtomicBool,
    count: &'a AtomicU64,
}

fn bump(c: &AtomicU64) -> u64 {
    c.fetch_add(1, Ordering::Relaxed)
}

fn twice(c: &AtomicU64) {
    bump(c);
    bump(&*c);
}

fn wait(w: &AtomicU32) -> u32 {
    w.fetch_add(2, Ordering::SeqCst);
    w.load(Ordering::SeqCst)
}

fn wrap(c: &AtomicU8) -> u8 {
    c.fetch_add(10, Ordering::Relaxed);
    c.load(Ordering::Relaxed)
}

fn stats() -> &'static Stats {
    &STATS
}

fn hits() -> &'static AtomicU64 {
    &STATS.hits
}

fn pick(first: bool, s: &Stats) -> &AtomicU64 {
    if first { &s.hits } else { &PLAIN }
}

fn see(w: &Watch) -> u64 {
    if w.on.load(Ordering::Relaxed) {
        twice(w.count);
    }
    w.count.load(Ordering::Relaxed)
}

pub fn run() -> String {
    let mut out = String::new();
    twice(&STATS.hits);
    bump(hits());
    hits().fetch_add(1, Ordering::Relaxed);
    twice(&PLAIN);
    out += &format!("{} {}\n", STATS.hits.load(Ordering::Relaxed), PLAIN.load(Ordering::Relaxed));
    out += &format!("{} {}\n", wait(&STATS.waits), wrap(&SMALL));
    let own = Stats { hits: AtomicU64::new(7), waits: AtomicU32::new(0) };
    bump(pick(true, &own));
    bump(pick(false, &own));
    out += &format!("{} {}\n", own.hits.load(Ordering::Relaxed), PLAIN.load(Ordering::Relaxed));
    let on = AtomicBool::new(true);
    let count = AtomicU64::new(40);
    let seen = see(&Watch { on: &on, count: &count });
    bump(&count);
    out += &format!("{seen} {}\n", count.load(Ordering::Relaxed));
    let held = hits();
    let again = held;
    bump(again);
    out += &format!("{}\n", held.load(Ordering::Relaxed));
    out
}
