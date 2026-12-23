//! Addresses of fields behind raw pointers to generic `repr(C)` structs, as bindgen's bitfield
//! units have.

use std::ffi::c_void;
use std::ptr::{addr_of, addr_of_mut};

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(at: *mut c_void);
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Unit<Storage> {
    storage: Storage,
}

impl<Storage: AsRef<[u8]> + AsMut<[u8]>> Unit<Storage> {
    unsafe fn raw_get(this: *const Self, at: usize) -> u8 {
        unsafe { *(addr_of!((*this).storage) as *const u8).add(at) }
    }

    unsafe fn raw_set(this: *mut Self, at: usize, to: u8) {
        unsafe { *(addr_of_mut!((*this).storage) as *mut u8).add(at) = to }
    }
}

#[repr(C)]
struct Desc {
    entry: u32,
    bits: Unit<[u8; 2]>,
    base: u16,
}

pub fn run() -> String {
    // SAFETY: asks for one `Desc`.
    let p = unsafe { malloc(size_of::<Desc>()) } as *mut Desc;
    // SAFETY: room for one `Desc`; every field is set before it is read.
    let (was, now, entry, base) = unsafe {
        (*p).entry = 1;
        (*p).base = 4;
        Unit::<[u8; 2]>::raw_set(addr_of_mut!((*p).bits), 0, 2);
        Unit::<[u8; 2]>::raw_set(addr_of_mut!((*p).bits), 1, 3);
        let was = Unit::<[u8; 2]>::raw_get(addr_of!((*p).bits), 1);
        Unit::<[u8; 2]>::raw_set(addr_of_mut!((*p).bits), 1, 9);
        let now = Unit::<[u8; 2]>::raw_get(addr_of!((*p).bits), 1);
        (was, now, (*p).entry, (*p).base)
    };
    // SAFETY: `p` came from `malloc`.
    unsafe { free(p.cast()) };
    format!("{was} {now} {entry} {base} {}", size_of::<Desc>())
}
