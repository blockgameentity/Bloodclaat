//! The address of what a local reference was made from is the pointer it was made from, alone or
//! as one part of a tuple, and is handed on to functions that read it.
type Iid = [u8; 16];

fn is(p: *const Iid) -> bool {
    unsafe { p.read()[0] == 3 }
}

fn alone(p: *const Iid) -> bool {
    let iid = unsafe { &*p };
    is(iid) && iid[1] == 4 && std::ptr::eq(iid as *const Iid, p)
}

fn tupled(n: *const u32, iid: *const Iid) -> bool {
    let (n, iid) = unsafe { (n.read(), &*iid) };
    n == 9 && is(iid) && is(&raw const *iid)
}

static FIRST: Iid = [3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
static NINE: u32 = 9;

fn main() {
    println!("{} {}", alone(&raw const FIRST), tupled(&raw const NINE, &raw const FIRST));
}
