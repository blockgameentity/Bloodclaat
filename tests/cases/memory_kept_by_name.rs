//@ gap: call to core::slice::raw::from_raw_parts_mut
//! The same of a function given by its name.
use std::sync::atomic::{AtomicUsize, Ordering};

static KEPT: AtomicUsize = AtomicUsize::new(0);

fn keep(b: &mut [u8]) {
    KEPT.store(b.as_mut_ptr() as usize, Ordering::Relaxed);
}

fn with(base: *mut u8, f: impl Fn(&mut [u8])) {
    let bytes = unsafe { std::slice::from_raw_parts_mut(base, 4) };
    f(bytes);
}

fn main() {
    let mut memory = [1u8; 4];
    with(memory.as_mut_ptr(), keep);
    unsafe { *(KEPT.load(Ordering::Relaxed) as *mut u8).add(1) = 7 };
    println!("{memory:?}");
}
