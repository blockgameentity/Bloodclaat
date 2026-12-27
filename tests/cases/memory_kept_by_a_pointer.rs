//@ gap: call to core::slice::raw::from_raw_parts_mut
//! The same of a function pointer read from a table: nothing says which function it leads to.
use std::sync::atomic::{AtomicUsize, Ordering};

static KEPT: AtomicUsize = AtomicUsize::new(0);

fn keep(b: &mut [u8]) {
    KEPT.store(b.as_mut_ptr() as usize, Ordering::Relaxed);
}

fn clear(b: &mut [u8]) {
    b.fill(0);
}

struct Step {
    run: fn(&mut [u8]),
}

fn with(base: *mut u8, step: &Step) {
    let bytes = unsafe { std::slice::from_raw_parts_mut(base, 4) };
    (step.run)(bytes);
}

fn main() {
    let mut memory = [1u8; 4];
    for step in [Step { run: clear }, Step { run: keep }] {
        with(memory.as_mut_ptr(), &step);
    }
    unsafe { *(KEPT.load(Ordering::Relaxed) as *mut u8).add(1) = 7 };
    println!("{memory:?}");
}
