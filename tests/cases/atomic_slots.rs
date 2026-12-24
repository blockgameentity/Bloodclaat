// Rows of atomics in a list, and cells in an array, reached through a shared reference.
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

struct Slot([AtomicU64; 8]);

struct Ring {
    slots: Box<[Slot]>,
    hle: [Cell<u64>; 4],
}

impl Ring {
    fn new(cap: usize) -> Ring {
        let slots: Vec<Slot> = (0..cap).map(|_| Slot(Default::default())).collect();
        Ring { slots: slots.into_boxed_slice(), hle: [const { Cell::new(0) }; 4] }
    }

    fn push(&self, at: usize, words: [u64; 8]) {
        let slot = &self.slots[at];
        for (cell, w) in slot.0.iter().zip(words) {
            cell.store(w, Ordering::Relaxed);
        }
    }

    fn read(&self, at: usize) -> u64 {
        let slot = &self.slots[at];
        let mut w = [0u64; 8];
        for (dst, cell) in w.iter_mut().zip(&slot.0) {
            *dst = cell.load(Ordering::Relaxed);
        }
        w.iter().sum()
    }

    fn flush(&self) -> u64 {
        let mut sum = 0;
        for cell in &self.hle {
            sum += cell.replace(0);
        }
        sum
    }
}

pub fn run() -> String {
    let ring = Ring::new(4);
    ring.push(1, [1, 2, 3, 4, 5, 6, 7, 8]);
    ring.hle[2].set(9);
    let first = ring.flush();
    format!("{} {} {first} {}", ring.read(1), ring.read(0), ring.flush())
}
