//! A boxed `repr(C)` object whose address is written through an out parameter, and null where there is none.
use std::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
struct Object {
    kind: u32,
    refs: AtomicU32,
}

fn made(kind: u32, out: *mut *const Object) -> u32 {
    if !out.is_aligned() {
        return 3;
    }
    if out.is_null() {
        return 1;
    }
    if kind == 0 {
        unsafe { out.write(std::ptr::null()) };
        return 2;
    }
    let object = Box::into_raw(Box::new(Object { kind, refs: AtomicU32::new(1) }));
    unsafe { out.write(object) };
    0
}

fn main() {
    for kind in [0, 7] {
        let mut slots = [std::ptr::null::<Object>(); 1];
        let code = made(kind, slots.as_mut_ptr());
        let out = slots[0];
        println!("{code} {} {}", out.is_null(), out.is_aligned());
        if !out.is_null() {
            let object = unsafe { &*out };
            println!("{} {}", object.kind, object.refs.fetch_add(1, Ordering::SeqCst));
            drop(unsafe { Box::from_raw(out.cast_mut()) });
        }
    }
    println!("{}", made(1, std::ptr::null_mut()));
}
