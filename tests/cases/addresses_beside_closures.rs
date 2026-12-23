//! The address of a local in a function that also has a closure, which captures another local.

use std::ffi::c_void;

unsafe extern "C" {
    fn memset(to: *mut c_void, byte: i32, n: usize) -> *mut c_void;
}

fn main() {
    let mut size = 0u32;
    let other = 4u32;
    let double = |x: u32| x + other;
    // SAFETY: the number's own bytes.
    unsafe { memset((&raw mut size).cast(), 1, 4) };
    println!("{size} {}", double(1));
}
