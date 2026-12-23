//! Raw pointers as addresses: null, casts, arithmetic in the pointee's stride, `NonNull`, layouts.
use std::mem::{align_of, size_of};
use std::ptr::{self, NonNull};

#[repr(C)]
pub struct Mixed {
    a: u8,
    b: u32,
    c: u16,
}

#[repr(C, packed)]
pub struct Tight {
    a: u8,
    b: u32,
    c: u16,
}

#[repr(C, align(32))]
pub struct Wide {
    a: [u16; 3],
}

#[repr(u16)]
pub enum Tag {
    One = 1,
    Two,
}

pub struct Node {
    next: *mut Node,
    name: *const u8,
    value: u32,
}

fn node(addr: usize) -> Node {
    Node { next: addr as *mut Node, name: ptr::null(), value: 7 }
}

pub fn run() -> String {
    let mut out = String::new();
    let p = 0x1000usize as *const u32;
    let q = p.wrapping_add(3);
    out.push_str(&format!("{} {} {}\n", q as usize, q.wrapping_sub(5) as usize, q.wrapping_offset(-2) as usize));
    out.push_str(&format!("{} {}\n", unsafe { q.offset_from(p) }, unsafe { p.offset_from(q) }));
    let m = p.cast::<Mixed>().wrapping_add(2);
    let t = p.cast::<Tight>().wrapping_add(2);
    let w = p.cast::<Wide>().wrapping_add(1);
    out.push_str(&format!("{} {} {}\n", m as usize, t as usize, w as usize));
    out.push_str(&format!("{} {}\n", p.wrapping_byte_add(5) as usize, q as u16));
    out.push_str(&format!("{} {} {}\n", size_of::<Mixed>(), size_of::<Tight>(), size_of::<Wide>()));
    out.push_str(&format!("{} {} {}\n", align_of::<Mixed>(), align_of::<Tight>(), align_of::<Wide>()));
    out.push_str(&format!("{} {} {}\n", size_of::<Tag>(), size_of::<[*const u8; 3]>(), size_of::<u128>()));
    let n = node(0);
    let other = node(64);
    out.push_str(&format!("{} {} {}\n", n.next.is_null(), other.next.is_null(), n.name == ptr::null()));
    out.push_str(&format!("{} {} {}\n", p < q, p == q, other.next as *const Node as usize + n.value as usize));
    let nothing: *mut u8 = ptr::null_mut();
    out.push_str(&format!("{} {}\n", NonNull::new(nothing).is_none(), NonNull::new(other.next).is_some()));
    let d = NonNull::<u64>::dangling();
    let e = unsafe { NonNull::new_unchecked(q as *mut u32) };
    out.push_str(&format!("{} {}\n", d.as_ptr() as usize, e.as_ptr().cast_const() as usize));
    out
}
