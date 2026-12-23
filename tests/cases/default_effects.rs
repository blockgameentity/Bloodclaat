use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static MADE: AtomicU64 = AtomicU64::new(0);

struct Numbered {
    n: u64,
}

impl Default for Numbered {
    fn default() -> Self {
        Numbered { n: MADE.fetch_add(1, Ordering::Relaxed) }
    }
}

#[derive(Default)]
struct Pair {
    first: Numbered,
    second: Numbered,
}

#[derive(Default)]
struct Shared {
    seen: Mutex<Vec<u64>>,
    held: Arc<Mutex<u64>>,
    pair: Pair,
}

pub fn run() -> String {
    let a = Numbered::default();
    let b: Numbered = Default::default();
    let s = Shared::default();
    s.seen.lock().unwrap().push(a.n);
    s.seen.lock().unwrap().push(b.n);
    *s.held.lock().unwrap() += 7;
    let again = s.held.clone();
    let t = Pair { second: Numbered { n: 40 }, ..Default::default() };
    let held = *again.lock().unwrap();
    let seen = s.seen.lock().unwrap().clone();
    format!("{:?} {} {} {} {} {}", seen, held, s.pair.first.n, s.pair.second.n, t.first.n, t.second.n)
}

fn main() {
    print!("{}", run());
}
