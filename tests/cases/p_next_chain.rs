// A `p_next` chain made with `ptr::from_ref` and `from_mut`: what the callee writes through it is
// seen in the Rust values afterwards.
use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Head {
    kind: u32,
    p_next: *mut c_void,
    count: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Link {
    kind: u32,
    p_next: *mut c_void,
    out: u64,
}

unsafe extern "C" fn fill(head: *mut Head) {
    unsafe {
        let mut next = (*head).p_next as *mut Link;
        while !next.is_null() {
            (*next).out = (*head).count * (*next).kind as u64;
            next = (*next).p_next as *mut Link;
        }
    }
}

fn main() {
    let call: unsafe extern "C" fn(*mut Head) = fill;
    let mut last = Link { kind: 3, p_next: std::ptr::null_mut(), out: 0 };
    let mut first = Link { kind: 2, p_next: std::ptr::from_mut(&mut last).cast(), out: 0 };
    let mut head = Head { kind: 1, p_next: std::ptr::from_mut(&mut first).cast(), count: 10 };
    unsafe { call(&mut head) };
    println!("{} {}", first.out, last.out);
    head.count = 7;
    unsafe { call(std::ptr::from_mut(&mut head)) };
    println!("{} {}", first.out, last.out);
}
