//! A COM object's table of methods: a static of `repr(C)` function pointers written as typed
//! fields is C data with one address, and its slots hold the functions.
#[repr(C)]
struct BlobVtbl {
    add_ref: extern "C" fn(u32) -> u32,
    size: extern "C" fn(u32, u32) -> u32,
}

extern "C" fn add_ref(refs: u32) -> u32 {
    refs + 1
}

extern "C" fn size(refs: u32, each: u32) -> u32 {
    refs * each
}

static BLOB_VTBL: BlobVtbl = BlobVtbl { add_ref, size };

fn main() {
    let at = &raw const BLOB_VTBL;
    println!("{} {}", at.is_null(), at == &raw const BLOB_VTBL);
    let slots = at.cast::<usize>();
    unsafe {
        let first: extern "C" fn(u32) -> u32 = std::mem::transmute(slots.read());
        let second: extern "C" fn(u32, u32) -> u32 = std::mem::transmute(slots.add(1).read());
        println!("{} {}", first(1), second(3, 10));
    }
}
