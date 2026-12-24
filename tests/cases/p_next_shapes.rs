// Addresses of C structs kept in pointer fields and variables, in the shapes ash code has: a tail
// pointer built up under conditions, a struct assigned after its `let`, locals bound together or in a closure, and one first assigned
// where it is linked.
use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Head {
    kind: u32,
    p_next: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Link {
    kind: u32,
    p_next: *const c_void,
    flags: u32,
}

impl Link {
    fn new(kind: u32) -> Self {
        Link { kind, p_next: std::ptr::null(), flags: 0 }
    }
    fn flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }
}

unsafe extern "C" fn walk(head: *const Head) -> u32 {
    unsafe {
        let mut sum = (*head).kind;
        let mut next = (*head).p_next as *const Link;
        while !next.is_null() {
            sum = sum * 100 + (*next).kind * 10 + (*next).flags;
            next = (*next).p_next as *const Link;
        }
        sum
    }
}

fn chain(first: bool, second: bool) -> u32 {
    let call: unsafe extern "C" fn(*const Head) -> u32 = walk;
    let mut a = Link::new(2);
    let mut b = Link::new(3);
    let mut tail: *const c_void = std::ptr::null();
    if first {
        a.p_next = tail;
        tail = std::ptr::from_mut(&mut a).cast();
    }
    if second {
        b.p_next = tail;
        tail = std::ptr::from_mut(&mut b).cast();
    }
    let head = Head { kind: 1, p_next: tail };
    unsafe { call(&head) }
}

fn assigned(more: bool) -> u32 {
    let call: unsafe extern "C" fn(*const Head) -> u32 = walk;
    let mut flags = Link::new(4);
    if more {
        flags = flags.flags(5);
    }
    let mut head = Head { kind: 1, p_next: std::ptr::null() };
    head.p_next = (&flags as *const Link).cast();
    unsafe { call(&head) }
}

fn late(more: bool) -> u32 {
    let call: unsafe extern "C" fn(*const Head) -> u32 = walk;
    let mut head = Head { kind: 1, p_next: std::ptr::null() };
    let mut link;
    if more {
        link = Link::new(6).flags(7);
        head.p_next = std::ptr::from_mut(&mut link).cast();
    }
    unsafe { call(&head) }
}

fn paired() -> u32 {
    let call: unsafe extern "C" fn(*const Head) -> u32 = walk;
    let (mut a, mut b) = (Link::new(8), Link::new(9));
    let mut tail: *const c_void = std::ptr::null();
    a.p_next = tail;
    tail = std::ptr::from_mut(&mut a).cast();
    b.p_next = tail;
    tail = std::ptr::from_mut(&mut b).cast();
    let head = Head { kind: 1, p_next: tail };
    unsafe { call(&head) }
}

fn closed() -> u32 {
    let ask = |kind: u32| {
        let call: unsafe extern "C" fn(*const Head) -> u32 = walk;
        let link = Link::new(kind);
        let mut head = Head { kind: 1, p_next: std::ptr::null() };
        head.p_next = std::ptr::from_ref(&link).cast();
        unsafe { call(&head) }
    };
    ask(4) + ask(5)
}

fn main() {
    println!("{}", closed());
    println!("{}", paired());
    println!("{} {} {}", chain(true, true), chain(true, false), chain(false, false));
    println!("{} {}", assigned(true), assigned(false));
    println!("{} {}", late(true), late(false));
}
