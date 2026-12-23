//! A `static` that holds atomics or locks is one value for good, changed through `&self`.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

static REPORTED: [[AtomicBool; 3]; 2] = [const { [const { AtomicBool::new(false) }; 3] }; 2];

struct Stat {
    name: &'static str,
    waits: AtomicU64,
}

static STAT: Stat = Stat { name: "stat", waits: AtomicU64::new(3) };

struct Sharded {
    shards: [Mutex<Vec<u32>>; 4],
    stat: Stat,
}

impl Sharded {
    fn add(&self, key: u32) -> u64 {
        let mut shard = self.shards[key as usize % 4].lock().unwrap();
        shard.push(key);
        self.stat.waits.fetch_add(1, Relaxed)
    }

    fn len(&self) -> usize {
        let mut n = 0;
        for i in 0..4 {
            n += self.shards[i].lock().unwrap().len();
        }
        n
    }
}

static SHARDED: Sharded = Sharded { shards: [const { Mutex::new(Vec::new()) }; 4], stat: Stat { name: "shards", waits: AtomicU64::new(0) } };

fn first(kind: usize, slot: usize) -> bool {
    !REPORTED[kind][slot].swap(true, Relaxed)
}

fn wait(s: &Stat) -> u64 {
    s.waits.fetch_add(2, Relaxed)
}

pub fn run() -> String {
    let a = [first(0, 1), first(0, 1), first(1, 2)];
    let b = [wait(&STAT), wait(&STAT), STAT.waits.load(Relaxed)];
    let c = [SHARDED.add(1), SHARDED.add(2), SHARDED.add(5)];
    format!("{a:?} {b:?} {} {c:?} {} {}", STAT.name, SHARDED.len(), SHARDED.stat.name)
}
