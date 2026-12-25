//! A COM object made by the program: a `repr(C)` struct that begins with the address of a static
//! vtable, followed by a reference count and a length, handed out as a pointer and called through it.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
struct BlobVtbl {
    add_ref: extern "C" fn(*mut Blob) -> u32,
    release: extern "C" fn(*mut Blob) -> u32,
    size: extern "C" fn(*mut Blob) -> usize,
}

#[repr(C)]
struct Blob {
    vtbl: &'static BlobVtbl,
    refs: AtomicU32,
    length: usize,
}

static BLOB_VTBL: BlobVtbl = BlobVtbl { add_ref: blob_add_ref, release: blob_release, size: blob_size };

extern "C" fn blob_add_ref(this: *mut Blob) -> u32 {
    unsafe { (*this).refs.fetch_add(1, Ordering::SeqCst) + 1 }
}

extern "C" fn blob_release(this: *mut Blob) -> u32 {
    let left = unsafe { (*this).refs.fetch_sub(1, Ordering::SeqCst) - 1 };
    if left == 0 {
        drop(unsafe { Box::from_raw(this) });
    }
    left
}

extern "C" fn blob_size(this: *mut Blob) -> usize {
    unsafe { (*this).length }
}

fn wrap_blob(length: usize) -> *mut c_void {
    Box::into_raw(Box::new(Blob { vtbl: &BLOB_VTBL, refs: AtomicU32::new(1), length })).cast()
}

fn main() {
    for n in 0..1000usize {
        let object = wrap_blob(n % 5);
        let this = object.cast::<Blob>();
        let vtbl = unsafe { *object.cast::<*const BlobVtbl>() };
        let size = unsafe { ((*vtbl).size)(this) };
        let two = unsafe { ((*vtbl).add_ref)(this) };
        let one = unsafe { ((*vtbl).release)(this) };
        let none = unsafe { ((*this).vtbl.release)(this) };
        if n < 6 {
            println!("{size} {two} {one} {none}");
        }
    }
}
