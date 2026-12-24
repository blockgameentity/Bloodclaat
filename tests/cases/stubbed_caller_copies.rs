// A function that ends as a stub still calls what it calls: the copies it needs are asked for, so
// what they cannot say is reported and counted, not left as "never used".
//@ gap: outer: call to std::backtrace
//@ gap: inner_u32: call to std::backtrace
use std::sync::atomic::{AtomicU64, Ordering};

static SEEN: AtomicU64 = AtomicU64::new(0);

trait Seen {
    fn see(&self);
}

impl Seen for u32 {
    fn see(&self) {
        SEEN.fetch_add(u64::from(*self), Ordering::SeqCst);
    }
}

// Copied per type: it calls a method that needs effects on its parameter.
fn inner<T: Seen>(t: T) {
    t.see();
    let _ = std::backtrace::Backtrace::capture();
}

fn outer() {
    let _ = std::backtrace::Backtrace::capture();
    inner(7u32);
}

pub fn run() -> String {
    outer();
    format!("{}", SEEN.load(Ordering::SeqCst))
}
