//! An atomic borrowed behind a raw pointer, used where it is made and through a local.

use std::sync::atomic::{AtomicU32, Ordering};

unsafe extern "C" {
    fn malloc(n: usize) -> *mut u8;
}

fn direct(p: *mut u32) -> u32 {
    unsafe { (*(p as *const AtomicU32)).fetch_add(2, Ordering::SeqCst) }
}

fn bound(p: *mut u32) -> u32 {
    let a = unsafe { &*(p as *const AtomicU32) };
    a.fetch_add(3, Ordering::SeqCst);
    a.load(Ordering::SeqCst)
}

fn main() {
    // SAFETY: four bytes, written before read.
    let p = unsafe { malloc(4) }.cast::<u32>();
    unsafe { p.write(1) };
    println!("{}", direct(p));
    println!("{}", bound(p));
}
