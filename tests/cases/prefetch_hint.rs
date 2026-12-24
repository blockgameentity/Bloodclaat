// A function that only prefetches is left out where it is called, with the address made for it.
// The set is still indexed, as Rust indexes it.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

fn line<T>(p: *const T) {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        std::arch::x86_64::_mm_prefetch::<{ std::arch::x86_64::_MM_HINT_T0 }>(p.cast::<i8>());
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = p;
}

struct Table {
    sets: Vec<[AtomicU64; 4]>,
}

fn prefetch(t: &Table, key: usize) {
    let set = &t.sets[key % t.sets.len()];
    let p = std::ptr::from_ref(set).cast::<u8>();
    for k in 0..4 {
        line(p.wrapping_add(k * 64));
    }
}

fn main() {
    let t = Table { sets: (0..3).map(|i| [AtomicU64::new(i), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)]).collect() };
    prefetch(&t, 7);
    line(&t.sets as *const _);
    println!("{}", t.sets[1][0].load(Relaxed));
}
