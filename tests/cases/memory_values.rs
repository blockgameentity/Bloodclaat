//! `mem::replace`, `swap`, `take` and `zeroed`, and wrappers read through pointers.
use std::alloc::{Layout, alloc, dealloc};
use std::mem;

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Tag(u8);

#[repr(C)]
pub struct Header {
    id: u32,
    flags: [u8; 3],
    live: bool,
    next: *const Header,
    weight: f32,
}

pub struct Queue {
    items: Vec<u32>,
    count: u32,
}

fn drain(q: &mut Queue) -> (Vec<u32>, u32) {
    (mem::take(&mut q.items), mem::replace(&mut q.count, 7))
}

pub fn run() -> String {
    let mut out = String::new();
    let mut q = Queue { items: vec![4, 5, 6], count: 3 };
    let (items, count) = drain(&mut q);
    out.push_str(&format!("{} {} {} {}\n", items.len(), count, q.items.len(), q.count));
    let (mut a, mut b) = (1u32, 2u32);
    mem::swap(&mut a, &mut b);
    out.push_str(&format!("{a} {b}\n"));
    let h: Header = unsafe { mem::zeroed() };
    out.push_str(&format!("{} {} {} {} {}\n", h.id, h.flags[2], h.live, h.next.is_null(), h.weight.to_bits()));
    unsafe {
        let l = Layout::new::<[Tag; 4]>();
        let p = alloc(l).cast::<Tag>();
        p.write(Tag(250));
        *p.add(1) = Tag(3);
        p.add(2).write(*p);
        out.push_str(&format!("{} {} {}\n", p.read().0, (*p.add(1)).0, (*p.add(2)).0));
        dealloc(p.cast::<u8>(), l);
    }
    out
}
