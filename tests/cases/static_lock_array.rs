//! A static that is an array of structs around locks, whose values hold atomics: a copy of the
//! array names the same locks, so it is held as the one lock in a struct is.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

struct Seen {
    times: [AtomicU64; 2],
}

struct Shard(Mutex<Vec<Seen>>);

const SHARD_BITS: usize = 3;
static LISTS: [Shard; 1 << SHARD_BITS] = [const { Shard(Mutex::new(Vec::new())) }; 1 << SHARD_BITS];

fn lists_of(this: usize) -> &'static Mutex<Vec<Seen>> {
    &LISTS[this % (1 << SHARD_BITS)].0
}

fn add(this: usize, n: u64) {
    lists_of(this).lock().unwrap().push(Seen { times: [AtomicU64::new(n), AtomicU64::new(0)] });
}

fn main() {
    add(1, 10);
    add(9, 11);
    std::thread::spawn(|| add(1, 12)).join().unwrap();
    add(2, 20);
    lists_of(1).lock().unwrap()[0].times[1].fetch_add(5, Relaxed);
    for this in 0..3 {
        let held = lists_of(this).lock().unwrap();
        let times: Vec<(u64, u64)> = held.iter().map(|s| (s.times[0].load(Relaxed), s.times[1].load(Relaxed))).collect();
        println!("{times:?}");
    }
}
