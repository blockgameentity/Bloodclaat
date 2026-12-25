//! References made from raw pointers only to reach fields, as COM objects are read.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

unsafe extern "C" {
    fn calloc(n: usize, size: usize) -> *mut c_void;
}

#[repr(C)]
struct Object {
    functions: *const c_void,
    bits: u32,
    refs: AtomicU32,
}

#[repr(C)]
struct Fence {
    object: Object,
    value: AtomicU64,
    flags: u32,
}

fn add_ref(this: *const Object) -> u32 {
    unsafe { &*this }.refs.fetch_add(1, Ordering::Relaxed) + 1
}
fn refs_of(this: *const Object) -> u32 {
    let refs = &unsafe { &*this }.refs;
    refs.load(Ordering::Relaxed)
}
fn completed(this: *const Object) -> u64 {
    let fence = unsafe { &*this.cast::<Fence>() };
    fence.value.store(u64::from(fence.flags) + 1, Ordering::SeqCst);
    fence.value.load(Ordering::Acquire) + u64::from(fence.object.bits)
}
fn flags(this: *const Object) -> u32 {
    unsafe { (*this.cast::<Fence>()).flags }
}
fn set_flags(this: *mut Fence, to: u32) {
    let fence = unsafe { &mut *this };
    fence.flags = to;
    fence.object.bits += 1;
}

fn main() {
    let p = unsafe { calloc(1, size_of::<Fence>()) }.cast::<Fence>();
    set_flags(p, 6);
    let o = p as *const Object;
    println!("{} {} {}", add_ref(o), add_ref(o), refs_of(o));
    println!("{} {}", completed(o), flags(o));
    matched();
}

// Two references made in one `let`, as a callback takes its arguments apart.
#[repr(C)]
struct Match {
    at: u64,
    hits: u64,
}

fn found(info: &u64, data: *mut u8) {
    let (info, m) = unsafe { (&*info, &mut *data.cast::<Match>()) };
    m.at = *info + 1;
    m.hits += 1;
}

fn matched() {
    let mut memory = vec![0u64; 2];
    let data = memory.as_mut_ptr() as *mut u8;
    found(&5, data);
    found(&7, data);
    println!("{} {}", memory[0], memory[1]);
}
