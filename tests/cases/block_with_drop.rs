//! A boxed slice taken from memory whose items have something to do where they end is a named gap.
//@ gap: a boxed slice of block_with_drop::Noisy taken from memory
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

struct Noisy {
    n: AtomicU32,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("ends {}", self.n.load(Relaxed));
    }
}

fn main() {
    let layout = std::alloc::Layout::array::<Noisy>(2).unwrap();
    let all: Box<[Noisy]> = unsafe {
        let p = std::alloc::alloc_zeroed(layout).cast::<Noisy>();
        Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, 2))
    };
    all[1].n.store(7, Relaxed);
}
