//! The address of a lent list's elements, passed on to functions that only read through it or
//! hand it back.

use std::ffi::c_void;

unsafe extern "C" {
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32;
}

fn equal(a: *const u8, b: *const u8, n: usize) -> bool {
    // SAFETY: both hold `n` bytes.
    unsafe { memcmp(a.cast(), b.cast(), n) == 0 }
}

fn end_of(start: *const u8, n: usize) -> *const u8 {
    // SAFETY: one past the end.
    unsafe { start.add(n) }
}

fn distance(end: *const u8, start: *const u8) -> usize {
    end as usize - start as usize
}

fn measure(a: &[u8], b: &[u8]) -> (bool, usize) {
    let same = a.len() == b.len() && equal(a.as_ptr(), b.as_ptr(), a.len());
    let start = a.as_ptr();
    (same, distance(end_of(start, a.len()), start))
}

fn main() {
    println!("{:?}", measure(&[1, 2, 3], &[1, 2, 3]));
    println!("{:?}", measure(&[1, 2], &[2, 1]));
}
