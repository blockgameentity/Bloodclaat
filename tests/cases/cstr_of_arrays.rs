//! `CStr::from_ptr` of the elements of a fixed array, directly and through a function.

use std::ffi::{c_char, CStr};

struct Name {
    text: [c_char; 16],
    bytes: [u8; 8],
}

impl Name {
    fn text(&self) -> &CStr {
        Self::read(self.text.as_ptr().cast())
    }

    fn read<'a>(p: *const u8) -> &'a CStr {
        // SAFETY: what is given holds a NUL.
        unsafe { CStr::from_ptr(p.cast()) }
    }
}

fn main() {
    let mut n = Name { text: [0; 16], bytes: *b"seven\0x\0" };
    for (to, from) in n.text.iter_mut().zip(*b"Linux") {
        *to = from as c_char;
    }
    println!("{:?}", n.text());
    n.text[0] = b'M' as c_char;
    println!("{:?}", n.text());
    // SAFETY: the array holds a NUL.
    let direct = unsafe { CStr::from_ptr(n.bytes.as_ptr().cast()) };
    println!("{:?} {}", direct, direct.count_bytes());
}
