//! The uses the program makes of a `DashMap`: counts added to by two threads, looked at and taken
//! down again.

use dashmap::DashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Default)]
struct Blocks {
    blocks: DashMap<u64, u32>,
    opened: AtomicU64,
}

impl Blocks {
    fn guard(&self, address: u64, blocks: u32) {
        *self.blocks.entry(address).or_insert(0) += blocks;
    }

    fn guarded(&self, address: u64) -> bool {
        self.blocks.contains_key(&(address / 4 * 4))
    }

    fn take(&self, address: u64) -> bool {
        let mut opened = false;
        if let Some(mut count) = self.blocks.get_mut(&address) {
            if *count > 0 {
                *count -= 1;
                opened = true;
            }
        }
        if opened {
            self.opened.fetch_add(1, Ordering::Relaxed);
        }
        opened
    }

    fn lower(&self, address: u64) -> Option<u32> {
        if let Some(count) = self.blocks.get_mut(&address) {
            let less = count.checked_sub(3000)?;
            return Some(less);
        }
        None
    }

    fn found(&self) -> u64 {
        let mut found = 0;
        for address in 0..100 {
            if let Some(count) = self.blocks.get_mut(&address) {
                if *count > 0 {
                    found = address;
                    break;
                }
            }
        }
        found
    }

    fn first(&self, address: u64) -> u32 {
        if let Some(count) = self.blocks.get_mut(&address) {
            return *count;
        }
        0
    }
}

fn main() {
    let first: DashMap<u64, u32> = DashMap::new();
    *first.entry(1).or_insert(0) += 2;
    let second = first.clone();
    *first.entry(3).or_insert(0) += 2;
    println!("{} {}", first.len(), second.len());
    let blocks = Arc::new(Blocks::default());
    println!("{} {}", blocks.blocks.len(), blocks.blocks.is_empty());
    let there = Arc::clone(&blocks);
    let other = std::thread::spawn(move || {
        for _ in 0..1000 {
            there.guard(8, 1);
        }
    });
    for _ in 0..1000 {
        blocks.guard(8, 2);
    }
    other.join().unwrap();
    blocks.guard(12, 1);
    println!("{} {}", blocks.first(8), blocks.first(99));
    println!("{} {} {}", blocks.guarded(9), blocks.guarded(100), blocks.blocks.len() + blocks.blocks.len());
    println!("{} {} {}", blocks.take(12), blocks.take(12), blocks.take(40));
    println!("{:?} {:?} {:?}", blocks.lower(12), blocks.lower(8), blocks.lower(77));
    println!("{} {}", blocks.found(), blocks.blocks.len());
    for index in 0..3 {
        if blocks.blocks.contains_key(&(index * 4)) {
            blocks.guard(index * 4, 1);
        }
    }
    println!("{} {}", blocks.first(8), blocks.opened.load(Ordering::Relaxed));
    let more: DashMap<String, u32> = DashMap::new();
    *more.entry(String::from("a")).or_insert(5) += 1;
    println!("{} {}", more.len(), more.contains_key(&String::from("a")));
}
