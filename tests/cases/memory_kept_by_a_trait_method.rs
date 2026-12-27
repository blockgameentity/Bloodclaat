//@ gap: call to core::slice::raw::from_raw_parts_mut
//! The same of a trait's method given by the trait's path: which impl it runs is not looked into, so it counts as one that keeps.
use std::sync::atomic::{AtomicUsize, Ordering};

static KEPT: AtomicUsize = AtomicUsize::new(0);

trait Fill {
    fn fill(b: &mut [u8]);
}

struct Keeps;

impl Fill for Keeps {
    fn fill(b: &mut [u8]) {
        KEPT.store(b.as_mut_ptr() as usize, Ordering::Relaxed);
    }
}

fn with(base: *mut u8, f: impl Fn(&mut [u8])) {
    let bytes = unsafe { std::slice::from_raw_parts_mut(base, 4) };
    f(bytes);
}

fn by<T: Fill>(base: *mut u8) {
    with(base, T::fill);
}

fn main() {
    let mut memory = [1u8; 4];
    by::<Keeps>(memory.as_mut_ptr());
    unsafe { *(KEPT.load(Ordering::Relaxed) as *mut u8).add(1) = 7 };
    println!("{memory:?}");
}
