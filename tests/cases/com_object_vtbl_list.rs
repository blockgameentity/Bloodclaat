//! A COM object with a list and a count: the list lies in a slot, which `release` and `size`
//! reach when C calls them through the vtable.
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
    data: Vec<u8>,
}

static BLOB_VTBL: BlobVtbl = BlobVtbl { add_ref: blob_add_ref, release: blob_release, size: blob_size };

extern "C" fn blob_add_ref(this: *mut Blob) -> u32 {
    unsafe { (*this).refs.fetch_add(1, Ordering::Relaxed) + 1 }
}

extern "C" fn blob_release(this: *mut Blob) -> u32 {
    let prev = unsafe { (*this).refs.fetch_sub(1, Ordering::AcqRel) };
    if prev == 1 {
        drop(unsafe { Box::from_raw(this) });
    }
    prev - 1
}

extern "C" fn blob_size(this: *mut Blob) -> usize {
    unsafe { (&(*this).data).len() }
}

fn wrap_blob(data: Vec<u8>) -> *mut c_void {
    Box::into_raw(Box::new(Blob { vtbl: &BLOB_VTBL, refs: AtomicU32::new(1), data })).cast()
}

fn main() {
    for n in 0..1000usize {
        let object = wrap_blob(vec![7 + (n % 3) as u8; n % 5 + 1]);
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
