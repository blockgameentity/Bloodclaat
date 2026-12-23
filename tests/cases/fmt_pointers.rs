//! `{:?}` of raw pointers, C function pointers and `PhantomData`, and the latter's default.
use std::marker::PhantomData;
use std::ptr::NonNull;

#[derive(Debug, Default)]
struct Marked<'a> {
    life: PhantomData<&'a ()>,
    raw: PhantomData<*const u8>,
    pair: PhantomData<(u32, [i8])>,
}

#[derive(Debug)]
struct Header {
    next: *mut Header,
    data: *const u8,
    callback: Option<unsafe extern "C" fn(u32)>,
}

pub fn run() -> String {
    let m = Marked::default();
    let h = Header { next: std::ptr::null_mut(), data: std::ptr::null(), callback: None };
    let at = 0x1f0 as *const u8;
    let n = NonNull::new(0x20 as *mut u32).unwrap();
    format!(
        "{m:?}\n{m:#?}\n{h:?}\n{h:#?}\n[{at:?}][{at:>10?}][{at:#?}] {n:?} {:?} {:?}",
        [at, std::ptr::null()],
        Some((n, PhantomData::<str>))
    )
}
