// The address of a list given to one call or copy, in functions that keep other pointers: a copy
// by `ptr`, a pointer's own method, a C function a closure captures the list for, and a function of
// the program that only reads through it.
unsafe extern "C" {
    fn memcmp(a: *const u8, b: *const u8, count: usize) -> i32;
}

struct Out {
    last: *const u8,
}

fn through_ptr(out: &mut Out, keys: &[u8], to: *mut u8) {
    out.last = std::ptr::null();
    unsafe { std::ptr::copy_nonoverlapping(keys.as_ptr(), to, keys.len()) };
}

fn through_method(out: &mut Out, keys: &[u8], to: *mut std::ffi::c_void) {
    out.last = std::ptr::null();
    unsafe { to.cast::<u8>().copy_from(keys.as_ptr(), keys.len()) };
}

fn run(mut f: impl FnMut() -> i32) -> i32 {
    f()
}

fn captured(n: usize) -> i32 {
    let mut bounce = vec![0u8; n];
    bounce[0] = 1;
    let other = vec![1u8];
    run(|| unsafe { memcmp(bounce.as_mut_ptr(), other.as_ptr(), 1) })
}

fn sum(values: *const u32, n: usize) -> u32 {
    let mut total = 0;
    for i in 0..n {
        total += unsafe { *values.add(i) };
    }
    total
}

enum Op {
    Many(Vec<u32>),
    None,
}

fn apply(out: &mut Out, op: &Op) -> u32 {
    out.last = std::ptr::null();
    match op {
        Op::Many(v) => sum(v.as_ptr(), v.len()),
        Op::None => 0,
    }
}

fn main() {
    println!("{}", viewed(Views::Some(vec![1, 2, 3])) + viewed(Views::None));
    let mut out = Out { last: std::ptr::null() };
    let mut to = [0u8; 4];
    through_ptr(&mut out, &[1, 2], to.as_mut_ptr());
    through_method(&mut out, &[3, 4], unsafe { to.as_mut_ptr().add(2) }.cast());
    let n = apply(&mut out, &Op::Many(vec![5, 6])) + apply(&mut out, &Op::None);
    println!("{to:?} {} {n} {}", captured(2), out.last.is_null());
}

// A list a match binds, given to a function that only adds up what lies there.
unsafe fn total(n: u32, at: *const u32) -> u32 {
    unsafe { std::slice::from_raw_parts(at, n as usize).iter().sum() }
}

enum Views {
    Some(Vec<u32>),
    None,
}

fn viewed(views: Views) -> u32 {
    match views {
        Views::Some(v) => unsafe { total(v.len() as u32, v.as_ptr()) },
        Views::None => 0,
    }
}
