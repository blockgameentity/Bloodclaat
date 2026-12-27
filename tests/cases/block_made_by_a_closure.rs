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
    println!(
        "{}",
        (1..4).map(|n| empty(n)).map(|b| b.len()).sum::<usize>()
    );
}
