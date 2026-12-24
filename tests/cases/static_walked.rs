// Statics with atomics walked: in a `for` over the array, by an adapter's closure, beside names,
// and borrowed whole under another name.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

struct Slot {
    at: AtomicU64,
    hits: AtomicU64,
}

static PENDING: [Slot; 3] = [const { Slot { at: AtomicU64::new(0), hits: AtomicU64::new(0) } }; 3];

static CODE: [(AtomicU64, AtomicU64); 2] = [const { (AtomicU64::new(0), AtomicU64::new(0)) }; 2];

#[repr(align(64))]
struct Padded(AtomicU64);

static CALLS: [Padded; 4] = [const { Padded(AtomicU64::new(0)) }; 4];

struct Counts {
    made: AtomicU64,
    lists: Mutex<Vec<u64>>,
}

static C: Counts = Counts { made: AtomicU64::new(0), lists: Mutex::new(Vec::new()) };

fn take(at: u64) -> bool {
    for slot in &PENDING {
        if slot.at.compare_exchange(0, at, Relaxed, Relaxed).is_ok() {
            slot.hits.fetch_add(1, Relaxed);
            return true;
        }
    }
    false
}

fn set(from: u64, to: u64) {
    for (s, e) in &CODE {
        if s.load(Relaxed) != 0 {
            continue;
        }
        e.store(to, Relaxed);
        s.store(from, Relaxed);
        break;
    }
}

fn inside(at: u64) -> bool {
    CODE.iter().any(|(s, e)| (s.load(Relaxed)..e.load(Relaxed)).contains(&at))
}

fn total() -> u64 {
    CALLS.iter().map(|c| c.0.load(Relaxed)).sum()
}

fn told() -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for (i, slot) in PENDING.iter().enumerate() {
        out.push((format!("slot{i}"), slot.hits.load(Relaxed)));
    }
    PENDING.iter().for_each(|slot| out.push(("slot".to_string(), slot.at.load(Relaxed))));
    out
}

fn count(n: u64) -> u64 {
    let c = &C;
    c.made.fetch_add(1, Relaxed);
    c.lists.lock().unwrap().push(n);
    c.made.load(Relaxed)
}

fn main() {
    println!("{} {} {} {}", take(5), take(6), take(7), take(8));
    set(10, 20);
    set(30, 40);
    set(50, 60);
    println!("{} {} {}", inside(15), inside(25), inside(39));
    CALLS[1].0.fetch_add(2, Relaxed);
    CALLS[3].0.fetch_add(5, Relaxed);
    println!("{}", total());
    println!("{:?}", told());
    println!("{} {}", count(1), count(2));
}
