//! Locals and fields that C writes through `&mut`, where a closure reads them afterwards.

use std::ffi::c_void;

unsafe extern "C" {
    fn posix_memalign(at: *mut *mut u8, align: usize, n: usize) -> i32;
    fn memset(to: *mut c_void, byte: i32, n: usize) -> *mut c_void;
}

struct Counter(u32, i64);

fn elements() -> [i64; 3] {
    let mut z = [0i64; 3];
    // SAFETY: one element's own bytes each.
    unsafe { memset((&mut z[0] as *mut i64).cast(), 1, 8) };
    // SAFETY: as above.
    unsafe { memset((&mut z[2] as *mut i64).cast(), 2, 8) };
    z
}

fn fill(c: &mut Counter) -> Option<u32> {
    let mut got = std::ptr::null_mut();
    // SAFETY: room for one pointer.
    let failed = unsafe { posix_memalign(&mut got, 16, 8) };
    let mut n = 0i64;
    // SAFETY: each is its own size.
    unsafe { memset((&mut n as *mut i64).cast(), 1, 8) };
    // SAFETY: the field's own bytes.
    unsafe { memset((&mut c.1 as *mut i64).cast(), 2, 8) };
    // SAFETY: the field's own bytes.
    unsafe { memset((&mut c.0 as *mut u32).cast(), 3, 4) };
    println!("{n} {}", c.1);
    (failed == 0).then(|| u32::from(got.is_null()) + c.0 + n as u32)
}

fn main() {
    let mut c = Counter(0, 0);
    println!("{:?}", fill(&mut c));
    println!("{:?}", elements());
}
