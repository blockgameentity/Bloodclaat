// References to statics that a function answers or a match chooses, whole, an element or a part.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

#[repr(align(64))]
struct Shard(Mutex<Option<u64>>);

static LISTS: [Shard; 4] = [const { Shard(Mutex::new(None)) }; 4];

fn list_of(at: usize) -> &'static Mutex<Option<u64>> {
    &LISTS[at % 4].0
}

fn shard_for(at: usize) -> &'static Shard {
    &LISTS[at % 4]
}

struct Counter {
    hits: AtomicU64,
}

static READ: Counter = Counter { hits: AtomicU64::new(0) };
static WRITE: Counter = Counter { hits: AtomicU64::new(0) };
static MANY: [Counter; 2] = [Counter { hits: AtomicU64::new(0) }, Counter { hits: AtomicU64::new(0) }];

fn counter(at: usize) -> &'static Counter {
    &MANY[at]
}

fn lap(write: bool, n: u64) {
    let counter = if write { &WRITE } else { &READ };
    counter.hits.fetch_add(n, Relaxed);
}

fn main() {
    *list_of(1).lock().unwrap() = Some(7);
    println!("{:?} {:?}", *shard_for(5).0.lock().unwrap(), *list_of(2).lock().unwrap());
    counter(1).hits.fetch_add(3, Relaxed);
    lap(true, 4);
    lap(false, 5);
    lap(true, 1);
    println!("{} {}", counter(1).hits.load(Relaxed), MANY[0].hits.load(Relaxed));
    println!("{} {}", READ.hits.load(Relaxed), WRITE.hits.load(Relaxed));
}
