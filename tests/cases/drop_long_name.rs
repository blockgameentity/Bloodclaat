//! Drop functions of generic types whose arguments make a name longer than Blood takes: each is cut
//! and still a name of its own.
use std::sync::atomic::{AtomicU32, Ordering};

static DROPS: AtomicU32 = AtomicU32::new(0);

struct ALongNameForSomethingThatCountsItsDrops(u32);

impl Drop for ALongNameForSomethingThatCountsItsDrops {
    fn drop(&mut self) {
        DROPS.fetch_add(self.0, Ordering::Relaxed);
    }
}

struct Holder<A, B, C> {
    a: A,
    b: B,
    c: C,
}

type Long = ALongNameForSomethingThatCountsItsDrops;

fn make(n: u32) -> Long {
    ALongNameForSomethingThatCountsItsDrops(n)
}

pub fn run() -> String {
    let mut out = String::new();
    {
        let h = Holder { a: Some(make(1)), b: vec![(make(10), 2u32)], c: (make(100), Some(make(1000))) };
        out += &format!("{} {} {}\n", h.a.is_some(), h.b.len(), h.c.1.is_some());
    }
    out += &format!("{}\n", DROPS.load(Ordering::Relaxed));
    {
        let h = Holder { a: Some(make(1)), b: vec![(make(10), 2u64)], c: (make(100), Some(make(1000))) };
        out += &format!("{} {} {}\n", h.a.is_some(), h.b.len(), h.c.1.is_some());
    }
    out += &format!("{}\n", DROPS.load(Ordering::Relaxed));
    out
}
