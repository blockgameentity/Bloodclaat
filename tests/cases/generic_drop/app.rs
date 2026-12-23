use std::sync::atomic::{AtomicU64, Ordering};

static LOG: AtomicU64 = AtomicU64::new(0);

fn note(tag: u8) {
    let so_far = LOG.load(Ordering::Relaxed);
    LOG.store(so_far * 10 + tag as u64, Ordering::Relaxed);
}

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        note(self.0);
    }
}

struct Pair<T> {
    first: T,
    second: T,
}

struct Guard<T> {
    tag: u8,
    kept: T,
}

impl<T> Drop for Guard<T> {
    fn drop(&mut self) {
        note(self.tag);
    }
}

pub fn run() -> String {
    {
        let pairs = vec![Pair { first: Noisy(1), second: Noisy(2) }];
        let guards = (Guard { tag: 3, kept: Noisy(4) }, 0u8);
        let plain = vec![Guard { tag: 5, kept: 6u64 }];
        note(pairs.len() as u8 + plain.len() as u8 + guards.1);
        note(pairs[0].first.0 + pairs[0].second.0 + guards.0.kept.0 + plain[0].kept as u8);
    }
    LOG.load(Ordering::Relaxed).to_string()
}
