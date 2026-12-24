// A derived `Debug` over an atomic alone, as `once_cell`'s, which no `Show` of Blood's can read.

use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug)]
struct Once {
    inner: AtomicUsize,
}

fn set(once: &Once, n: usize) {
    once.inner.store(n, Ordering::SeqCst);
}

pub fn run() -> String {
    let once = Once { inner: AtomicUsize::new(3) };
    set(&once, 5);
    format!("{:?}", once)
}
