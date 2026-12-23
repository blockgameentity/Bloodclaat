// Zeroed memory of C structs, as a libc struct is before a call fills it in.
use std::mem::{self, MaybeUninit};

const PAD: usize = 16 - 2;

#[repr(C)]
struct Storage {
    family: u16,
    pad: [u8; PAD],
    align: usize,
}

#[repr(C)]
struct Outer {
    inner: Storage,
    ids: [[u32; 2]; 3],
    on: bool,
    at: *const u8,
}

fn main() {
    let s: Storage = unsafe { mem::zeroed() };
    let o = unsafe { mem::zeroed::<Outer>() };
    let m = unsafe { MaybeUninit::<Outer>::zeroed().assume_init() };
    println!("{} {} {} {}", s.family, s.pad.len(), s.pad[13], s.align);
    println!("{} {} {} {}", o.inner.family, o.ids[2][1], o.on, o.at.is_null());
    println!("{} {}", m.inner.align, m.ids[0][0]);
}
