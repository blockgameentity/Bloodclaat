// Statics declared inside a closure, and in a closure within one.
use std::sync::atomic::{AtomicU32, Ordering};

fn run(x: u32) -> u32 {
    let f = |v: u32| {
        static HITS: AtomicU32 = AtomicU32::new(0);
        static STEPS: [u32; 3] = [10, 20, 30];
        let g = || {
            static DEEP: AtomicU32 = AtomicU32::new(100);
            DEEP.fetch_add(1, Ordering::Relaxed)
        };
        v + HITS.fetch_add(1, Ordering::Relaxed) + STEPS[(v % 3) as usize] + g()
    };
    f(x) + f(x + 1)
}

fn other() -> u32 {
    (0..2)
        .map(|_| {
            static HITS: AtomicU32 = AtomicU32::new(7);
            HITS.fetch_add(2, Ordering::Relaxed)
        })
        .sum()
}

fn main() {
    println!("{}", run(1));
    println!("{}", run(1));
    println!("{} {}", other(), other());
}
