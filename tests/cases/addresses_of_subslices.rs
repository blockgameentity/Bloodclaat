//! The address of the elements of a subslice, of a list that a parameter lends or a local keeps.

use std::ffi::c_void;

unsafe extern "C" {
    fn memset(to: *mut c_void, byte: i32, n: usize) -> *mut c_void;
}

fn fill(y: &[u8], x: &mut [u8], n: usize) -> u64 {
    let y = &y[1..n];
    let x = &mut x[1..n];
    // SAFETY: both have `n - 1` elements.
    unsafe { memset(x.as_mut_ptr().cast(), 7, x.len()) };
    let mut sum = 0;
    for i in 0..y.len() {
        // SAFETY: within `y`.
        sum += unsafe { *y.as_ptr().add(i) } as u64;
    }
    sum
}

fn main() {
    let y = [1u8, 2, 3, 4, 5];
    let mut x = vec![0u8; 5];
    let sum = fill(&y, &mut x, 4);
    println!("{sum} {x:?}");
    let mut own = vec![0u8; 6];
    let middle = &mut own[2..5];
    let last = &mut middle[1..];
    // SAFETY: two elements.
    unsafe { memset(last.as_mut_ptr().cast(), 9, last.len()) };
    println!("{own:?}");
}
