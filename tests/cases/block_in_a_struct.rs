//! A boxed slice taken from memory that no static keeps has to be freed where it is dropped, which is a named gap.
//@ gap: Table keeps a block of it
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

struct Table {
    seen: Box<[Seen]>,
}

fn main() {
    let t = Table { seen: empty(2) };
    println!("{}", t.seen[1].n.load(Relaxed));
}
