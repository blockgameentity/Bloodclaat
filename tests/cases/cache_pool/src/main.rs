//@ gaps-in: regex-automata

use regex_automata::util::pool::{Pool, PoolGuard};
use std::sync::atomic::{AtomicU32, Ordering};

static MADE: AtomicU32 = AtomicU32::new(0);

struct Cache {
    seen: Vec<u32>,
}

struct Search {
    step: u32,
    pool: Pool<Cache>,
}

/// Holds its guard, as an iterator over matches does.
struct Steps<'a> {
    cache: PoolGuard<'a, Cache, fn() -> Cache>,
    left: u32,
}

fn create() -> Cache {
    MADE.fetch_add(1, Ordering::Relaxed);
    Cache { seen: Vec::new() }
}

fn push(cache: &mut Cache, n: u32) {
    cache.seen.push(n);
}

impl Search {
    fn run(&self, from: u32) -> u32 {
        let mut guard = self.pool.get();
        guard.seen.clear();
        push(&mut guard, from);
        push(&mut guard, from + self.step);
        let sum = guard.seen.iter().sum();
        PoolGuard::put(guard);
        sum
    }

    fn steps(&self, left: u32) -> Steps<'_> {
        Steps { cache: self.pool.get(), left }
    }
}

impl Iterator for Steps<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        push(&mut self.cache, self.left);
        Some(self.cache.seen.len())
    }
}

fn main() {
    let search = Search { step: 3, pool: Pool::new(create) };
    println!("{} {}", search.run(2), search.run(10));
    println!("made {}", MADE.load(Ordering::Relaxed));
    // One held here, so the search inside has a second.
    let mut held = search.pool.get();
    held.seen.clear();
    held.seen.push(1);
    println!("{} {}", search.run(2), search.run(10));
    println!("{} made {}", held.seen.len(), MADE.load(Ordering::Relaxed));
    drop(held);
    let mut lens = Vec::new();
    for len in search.steps(3) {
        lens.push(len as u32 + search.run(len as u32));
    }
    println!("{lens:?} made {}", MADE.load(Ordering::Relaxed));
}
