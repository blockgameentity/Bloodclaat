//! A part of an array of atomic statics and a row of one walked: with a loop, numbered, asked for
//! `any` and collected.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static FRAMES: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
static FDS: [[AtomicU64; 3]; 2] = [const { [const { AtomicU64::new(0) }; 3] }; 2];

fn dump(seen: usize) {
    for (i, pc) in FRAMES[..seen].iter().enumerate() {
        print!("{i}:{} ", pc.load(Relaxed));
    }
    println!();
}

fn any(from: usize, to: usize) -> bool {
    FRAMES[from..to].iter().any(|w| w.load(Relaxed) != 0)
}

fn disarm(i: usize) {
    for (opened, slot) in FDS[i].iter().enumerate() {
        slot.store((i * 10 + opened) as u64, Relaxed);
    }
    for slot in &FDS[i] {
        print!("{} ", slot.load(Relaxed));
    }
    println!();
}

fn main() {
    for i in 0..3 {
        FRAMES[i].store(10 + i as u64, Relaxed);
    }
    dump(3);
    dump(0);
    println!("{} {} {}", any(1, 3), any(3, 8), any(4, 4));
    let tail: Vec<u64> = FRAMES[1..].iter().map(|a| a.load(Relaxed)).collect();
    println!("{tail:?}");
    disarm(1);
    disarm(0);
    println!("{}", FDS[1][2].load(Relaxed));
}
