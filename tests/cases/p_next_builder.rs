// ash's `push_next`: a builder keeps the address of the struct it is lent.
use std::ffi::c_void;
use std::marker::PhantomData;

#[repr(C)]
#[derive(Clone, Copy)]
struct Head<'a> {
    kind: u32,
    p_next: *mut c_void,
    count: u64,
    lent: PhantomData<&'a ()>,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Link {
    kind: u32,
    p_next: *mut c_void,
    out: u64,
}

impl<'a> Head<'a> {
    fn push_next(mut self, next: &'a mut Link) -> Self {
        next.p_next = self.p_next;
        self.p_next = std::ptr::from_mut(next).cast();
        self
    }
}

unsafe extern "C" fn fill(head: *mut Head<'_>) {
    unsafe {
        let mut next = (*head).p_next as *mut Link;
        while !next.is_null() {
            (*next).out = (*head).count * (*next).kind as u64;
            next = (*next).p_next as *mut Link;
        }
    }
}

fn main() {
    let call: unsafe extern "C" fn(*mut Head<'_>) = fill;
    let mut first = Link { kind: 2, p_next: std::ptr::null_mut(), out: 0 };
    let mut last = Link { kind: 3, p_next: std::ptr::null_mut(), out: 0 };
    let mut head = Head { kind: 1, p_next: std::ptr::null_mut(), count: 10, lent: PhantomData }.push_next(&mut last).push_next(&mut first);
    unsafe { call(&mut head) };
    head.count += 7;
    unsafe { call(&mut head) };
    println!("{} {}", first.out, last.out);
}
