//! An `Arc` of an atomic alone is one value to every holder.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::Arc;
use std::thread;

struct Sampler {
    stop: Arc<AtomicBool>,
    seen: Arc<AtomicU64>,
}


fn main() {
    let s = Sampler { stop: Arc::new(AtomicBool::new(false)), seen: Arc::new(AtomicU64::new(0)) };
    let (stop, seen) = (s.stop.clone(), Arc::clone(&s.seen));
    let t = thread::spawn(move || {
        seen.fetch_add(7, SeqCst);
        stop.store(true, SeqCst);
    });
    t.join().unwrap();
    println!("{} {}", s.stop.load(SeqCst), s.seen.load(SeqCst));
    others();
}

#[derive(Default, Debug)]
struct Counts {
    hits: Arc<AtomicU64>,
    name: String,
}

fn bump(at: &Arc<AtomicU64>, by: u64) -> u64 {
    at.fetch_add(by, SeqCst);
    at.load(SeqCst)
}

fn fresh() -> Arc<AtomicU64> {
    Arc::new(AtomicU64::new(40))
}

fn others() {
    let made = fresh();
    let all: Vec<Arc<AtomicU64>> = (0..3).map(|_| Arc::clone(&made)).collect();
    for at in &all {
        bump(at, 1);
    }
    println!("{} {}", bump(&made, 0), all[2].load(SeqCst));
    let a = Counts::default();
    let b = Counts { hits: a.hits.clone(), name: "b".to_string() };
    bump(&b.hits, 5);
    let c = Counts::default();
    println!("{:?} {:?} {}{}", a, c, b.name, b.hits.swap(0, SeqCst));
}
