// A static of raw pointers into other statics, handed out by address, as a C runtime's
// `localeconv` is: the address stays one, and what is read through it is what Rust reads.
use std::ffi::{c_char, CStr};

#[repr(C)]
pub struct Conv {
    point: *const c_char,
    sep: *const c_char,
    digits: c_char,
    wide: *const u16,
}
unsafe impl Sync for Conv {}

struct Names([*const c_char; 2]);
unsafe impl Sync for Names {}

fn conv() -> *mut Conv {
    static DECIMAL: [c_char; 2] = [b'.' as c_char, 0];
    static EMPTY: [c_char; 1] = [0];
    static WDECIMAL: [u16; 2] = [b'.' as u16, 0];
    static CONV: Conv = Conv { point: DECIMAL.as_ptr(), sep: EMPTY.as_ptr(), digits: 127, wide: WDECIMAL.as_ptr() };
    &CONV as *const Conv as *mut Conv
}

fn names() -> *const *const c_char {
    static C_NAME: [c_char; 2] = [b'C' as c_char, 0];
    static NAMES: Names = Names([C_NAME.as_ptr(), C_NAME.as_ptr()]);
    NAMES.0.as_ptr()
}

fn main() {
    let c = conv();
    unsafe {
        println!("{:?} {:?}", CStr::from_ptr((*c).point), CStr::from_ptr((*c).sep));
        println!("{} {}", (*c).digits, *(*c).wide);
        let n = names();
        println!("{:?} {}", CStr::from_ptr(*n.add(1)), *n == *n.add(1));
    }
    println!("{} {}", conv() == c, names() == names());
}
