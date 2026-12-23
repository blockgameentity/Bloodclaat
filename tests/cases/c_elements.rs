// The address of an element handed to C stands for that element and the ones after it: of a `Vec`,
// a borrowed slice, at an index worked out at run time, to be read, and of C structs.
use std::ffi::c_void;

unsafe extern "C" {
    fn memset(at: *mut c_void, byte: i32, len: usize) -> *mut c_void;
    fn memcpy(to: *mut c_void, from: *const c_void, len: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, len: usize) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Pair {
    a: u32,
    b: u32,
}

fn fill(out: &mut [u8], from: usize) {
    unsafe { memset(&mut out[from] as *mut u8 as *mut c_void, 5, out.len() - from) };
}

fn main() {
    let mut wide = vec![0i64; 3];
    unsafe { memset((&mut wide[0] as *mut i64).cast(), 1, 24) };
    println!("{wide:?}");
    let mut bytes = [0u8; 6];
    fill(&mut bytes, 2);
    println!("{bytes:?}");
    let from = [7u32, 8, 9, 10];
    let at = from.len() - 3;
    let mut to = vec![0u32; 3];
    unsafe { memcpy((&mut to[0] as *mut u32).cast(), (&from[at] as *const u32).cast(), 12) };
    println!("{to:?}");
    let same = unsafe { memcmp((&to[0] as *const u32).cast(), (&from[1] as *const u32).cast(), 12) };
    println!("{same}");
    let mut pairs = [Pair { a: 1, b: 2 }, Pair { a: 3, b: 4 }, Pair { a: 5, b: 6 }];
    let more = [Pair { a: 7, b: 8 }, Pair { a: 9, b: 10 }];
    unsafe { memcpy((&mut pairs[1] as *mut Pair).cast(), (&more[0] as *const Pair).cast(), 16) };
    for p in &pairs {
        println!("{} {}", p.a, p.b);
    }
}
