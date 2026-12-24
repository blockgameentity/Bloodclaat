// The address of a static C holds, handed out as a pointer and written through.

use std::sync::atomic::{AtomicI32, AtomicU64, Ordering::Relaxed};

static MODE: AtomicI32 = AtomicI32::new(3);
static COUNTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn mode_at() -> *mut i32 {
    unsafe { (&raw const MODE as *mut AtomicI32).cast::<i32>() }
}

fn first_count() -> *mut u64 {
    (&raw const COUNTS).cast_mut().cast::<u64>()
}

fn main() {
    let p = mode_at();
    println!("{}", unsafe { *p });
    unsafe { *p = 9 };
    println!("{} {}", MODE.load(Relaxed), mode_at() == p);
    MODE.store(12, Relaxed);
    println!("{}", unsafe { p.read() });
    unsafe { first_count().add(1).write(5) };
    println!("{} {}", COUNTS[1].load(Relaxed), COUNTS[0].load(Relaxed));
}
