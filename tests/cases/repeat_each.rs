//! `[const { X }; N]` of what cannot be copied: each element its own value.

use std::cell::Cell;
use std::sync::atomic::{AtomicU16, AtomicU32, AtomicU64, AtomicU8, Ordering};

static FREES: [AtomicU32; 1 << 12] = [const { AtomicU32::new(0) }; 1 << 12];
const BUCKETS: usize = 1 << 10;
static FILTER: [AtomicU16; BUCKETS] = [const { AtomicU16::new(0) }; BUCKETS];
static PREVIEW: [[AtomicU8; 32]; 300] = [const { [const { AtomicU8::new(0) }; 32] }; 300];

struct Slot {
    key: AtomicU64,
    count: AtomicU32,
}

struct Set {
    slots: [Slot; 4],
}

impl Set {
    const fn new() -> Self {
        Self { slots: [const { Slot { key: AtomicU64::new(0), count: AtomicU32::new(0) } }; 4] }
    }
}

static SETS: [Set; 1024] = [const { Set::new() }; 1024];

struct Hist {
    buckets: [AtomicU64; 512],
}

impl Hist {
    fn new() -> Self {
        Hist { buckets: [const { AtomicU64::new(0) }; 512] }
    }
}

struct Versions([AtomicU64; BUCKETS]);

impl Versions {
    fn new() -> Self {
        Self([const { AtomicU64::new(1) }; BUCKETS])
    }
}

fn main() {
    FREES[5].fetch_add(2, Ordering::SeqCst);
    FILTER[1023].fetch_add(3, Ordering::SeqCst);
    PREVIEW[299][31].store(9, Ordering::SeqCst);
    SETS[1023].slots[3].count.fetch_add(4, Ordering::SeqCst);
    SETS[1023].slots[3].key.store(11, Ordering::SeqCst);
    println!("{} {}", FREES[5].load(Ordering::SeqCst), FREES[6].load(Ordering::SeqCst));
    println!("{} {}", FILTER[1023].load(Ordering::SeqCst), FILTER[0].load(Ordering::SeqCst));
    println!("{} {}", PREVIEW[299][31].load(Ordering::SeqCst), PREVIEW[298][31].load(Ordering::SeqCst));
    println!("{} {} {}", SETS[1023].slots[3].count.load(Ordering::SeqCst), SETS[1023].slots[3].key.load(Ordering::SeqCst), SETS[0].slots[0].count.load(Ordering::SeqCst));
    let h = Hist::new();
    h.buckets[511].fetch_add(7, Ordering::SeqCst);
    println!("{} {}", h.buckets[511].load(Ordering::SeqCst), h.buckets[0].load(Ordering::SeqCst));
    let v = Versions::new();
    v.0[700].fetch_add(1, Ordering::SeqCst);
    println!("{} {}", v.0[700].load(Ordering::SeqCst), v.0[701].load(Ordering::SeqCst));
    let cells = [const { Cell::new(0u32) }; 400];
    cells[399].set(5);
    println!("{} {}", cells[399].get(), cells[398].get());
    let lists: [Vec<u32>; 3] = [const { Vec::new() }; 3];
    println!("{}", lists.len());
}
