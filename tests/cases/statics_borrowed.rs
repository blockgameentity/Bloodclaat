// A counter static borrowed into a local, and one handed to a closure.
use std::sync::atomic::{AtomicU64, Ordering};
struct Counter(AtomicU64);
struct Site {
    taken: AtomicU64,
    waited: AtomicU64,
}
impl Site {
    const fn new() -> Self {
        Site { taken: AtomicU64::new(0), waited: AtomicU64::new(0) }
    }
}
static READS: Counter = Counter(AtomicU64::new(3000));
static WRITES: Counter = Counter(AtomicU64::new(5000));
static STATS: [Site; 3] = [const { Site::new() }; 3];
fn note(i: usize, n: u64) {
    let st = &STATS[i];
    st.taken.fetch_add(1, Ordering::Relaxed);
    st.waited.fetch_add(n, Ordering::Relaxed);
}
fn main() {
    note(1, 5);
    note(1, 7);
    note(2, 1);
    let ms = |c: &Counter| c.0.load(Ordering::Relaxed) / 1000;
    println!("{} {}", ms(&READS), ms(&WRITES));
    for i in 0..3 {
        println!("{} {}", STATS[i].taken.load(Ordering::Relaxed), STATS[i].waited.load(Ordering::Relaxed));
    }
}
