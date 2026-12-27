//! A boxed slice taken from memory that no static keeps has to be freed where it is dropped, which is a named gap.
//@ gap: a block of it is not kept by a `static` `OnceLock`
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

struct Seen {
    n: AtomicU32,
}

fn empty(n: usize) -> Box<[Seen]> {
    let layout = std::alloc::Layout::array::<Seen>(n).unwrap();
    unsafe {
        let p = std::alloc::alloc_zeroed(layout).cast::<Seen>();
        Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n))
    }
}

fn main() {
    for i in 1..4 {
        println!(
            "{}",
            empty(i)
                .iter()
                .map(|s| s.n.fetch_add(2, Relaxed) + 1)
                .sum::<u32>()
        );
    }
}
