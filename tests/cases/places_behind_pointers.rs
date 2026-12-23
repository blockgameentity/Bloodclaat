use std::alloc::{alloc, dealloc, Layout};

#[repr(C)]
#[derive(Clone, Copy)]
struct Inner {
    tag: u8,
    values: [u16; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Node {
    flag: u8,
    count: u64,
    inner: Inner,
    next: *mut Node,
}

struct Loose {
    a: u8,
    b: u64,
    c: u16,
}

fn index(count: &mut usize) -> usize {
    *count += 1;
    println!("index {}", *count);
    *count - 1
}

fn value(v: u16) -> u16 {
    println!("value {}", v);
    v
}

fn show(p: *const Node) {
    unsafe {
        let whole = *p;
        println!("{} {} {} {}", (*p).flag, whole.count, (*p).inner.tag, (*p).inner.values[2]);
        println!("{}", (*p).next.is_null());
    }
}

fn main() {
    let layout = Layout::new::<Node>();
    println!("{} {}", layout.size(), layout.align());
    unsafe {
        let p = alloc(layout) as *mut Node;
        *p = Node { flag: 1, count: 2, inner: Inner { tag: 3, values: [4, 5, 6] }, next: std::ptr::null_mut() };
        show(p);
        (*p).count += 40;
        (*p).inner.tag = 9;
        (*p).inner.values[2] += 100;
        let mut n = 0;
        (*p).inner.values[index(&mut n)] = value(7);
        (*p).inner.values[index(&mut n)] += value(8);
        (*p).next = p;
        show(p);
        let count = &raw mut (*p).count;
        *count = 1000;
        let third = std::ptr::addr_of!((*p).inner.values[2]);
        println!("{} {}", (*p).count, *third);
        let copied = (*p).inner;
        (*p).inner.values[0] = 55;
        println!("{} {}", copied.values[0], (*p).inner.values[0]);
        println!("{}", (*(*p).next).count);
        dealloc(p as *mut u8, layout);

        let loose = Layout::new::<Loose>();
        let q = alloc(loose).cast::<Loose>();
        (*q).a = 1;
        (*q).b = u64::MAX;
        (*q).c = 3;
        println!("{} {} {} {}", loose.size(), (*q).a, (*q).b, (*q).c);
        dealloc(q.cast(), loose);
    }
}
