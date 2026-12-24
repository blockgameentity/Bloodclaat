//! A `const` of an atomic is a new one at each use: what is stored in one use is not read by the
//! next, a repeat of it makes separate atomics, and a `static` made from it has its own.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::SeqCst};

const C: AtomicU32 = AtomicU32::new(5);
static S: AtomicU32 = C;

struct Counters {
    made: AtomicU64,
    spare: AtomicU64,
}

const Z: AtomicU64 = AtomicU64::new(3);
static BOTH: Counters = Counters { made: Z, spare: Z };

fn count(n: &AtomicU64) {
    n.fetch_add(1, SeqCst);
}

fn main() {
    C.store(1, SeqCst);
    println!("{}", C.load(SeqCst));
    let many = [C; 8];
    many[2].fetch_add(10, SeqCst);
    println!("{:?}", many.iter().map(|a| a.load(SeqCst)).collect::<Vec<_>>());
    S.fetch_add(1, SeqCst);
    println!("{} {}", S.load(SeqCst), C.load(SeqCst));
    count(&BOTH.made);
    println!("{} {} {}", BOTH.made.load(SeqCst), BOTH.spare.load(SeqCst), Z.load(SeqCst));
}
