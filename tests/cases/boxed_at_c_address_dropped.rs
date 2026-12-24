//! A boxed struct with a `Drop` impl kept at its C address: ending the box runs it once, on the
//! memory, before the memory is freed.

use std::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
struct Counted {
    refs: AtomicU32,
    weight: u32,
    ended: *mut u32,
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.weight += 1;
        println!("drop of weight {}", self.weight);
        // SAFETY: the counter outlives the object.
        unsafe { *self.ended += self.weight };
    }
}

fn release(this: *mut Counted) {
    // SAFETY: the object lives.
    if unsafe { &*this }.refs.fetch_sub(1, Ordering::AcqRel) == 1 {
        // SAFETY: that was the last reference to the box.
        drop(unsafe { Box::from_raw(this) });
    }
}


unsafe extern "C" {
    fn calloc(n: usize, size: usize) -> *mut u32;
}

fn main() {
    // SAFETY: room for one count.
    let ended = unsafe { calloc(1, 4) };
    for weight in [1, 10] {
        let this = Box::into_raw(Box::new(Counted { refs: AtomicU32::new(2), weight, ended }));
        release(this);
        println!("held {}", unsafe { *ended });
        release(this);
        println!("released {}", unsafe { *ended });
    }
}
