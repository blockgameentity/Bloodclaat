//! A number behind a `&mut` parameter, of a function or a closure, handed to C to write.

use std::ffi::c_void;

unsafe extern "C" {
    fn memset(to: *mut c_void, byte: i32, n: usize) -> *mut c_void;
    fn memcpy(to: *mut u32, from: *const u32, n: usize) -> *mut c_void;
}

pub struct Table {
    pub copy: unsafe extern "C" fn(*mut u32, *const u32, usize) -> *mut c_void,
}

fn set(count: &mut u32) {
    // SAFETY: the number's own four bytes.
    unsafe { memset(count as *mut u32 as *mut c_void, 1, 4) };
}

fn give(count: &mut u32, to: &mut u64, table: &Table, from: &[u32]) -> bool {
    // SAFETY: as many bytes as each number has.
    let first = unsafe { (table.copy)(count, from.as_ptr(), 4) };
    // SAFETY: as above.
    unsafe { memset(to as *mut u64 as *mut c_void, 2, 8) };
    !first.is_null()
}

fn count(f: impl Fn(&mut u32, *const u32)) -> u32 {
    let mut n = 9u32;
    let from = [41u32];
    f(&mut n, from.as_ptr());
    n
}

fn main() {
    let table = Table { copy: memcpy };
    let mut a = 0u32;
    set(&mut a);
    println!("{a}");
    let mut wide = 0u64;
    let done = give(&mut a, &mut wide, &table, &[7]);
    println!("{a} {wide} {done}");
    let n = count(|count, data| {
        // SAFETY: one number from one number.
        unsafe { (table.copy)(count, data, 4) };
    });
    println!("{n}");
}
