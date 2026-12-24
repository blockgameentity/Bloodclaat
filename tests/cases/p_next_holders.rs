// A struct that links its own fields into a chain its caller uses, as a feature builder does, and
// a `p_next` set to what a reference parameter points at.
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
    value: u32,
}

struct Chain {
    features: Link,
}

impl Chain {
    fn link(&mut self, on: bool, tail: *const c_void) -> *const c_void {
        if !on {
            return tail;
        }
        self.features.value = 8;
        self.features.p_next = tail;
        std::ptr::from_mut(&mut self.features).cast()
    }
}

struct Hint(Link);

impl Hint {
    fn link(&mut self, tail: *const c_void) -> *const c_void {
        self.0.p_next = tail;
        std::ptr::from_ref(&self.0).cast()
    }
}

unsafe extern "C" fn walk(head: *const Head) -> u32 {
    unsafe {
        let mut sum = (*head).kind;
        let mut next = (*head).p_next as *const Link;
        while !next.is_null() {
            sum = sum * 1000 + (*next).kind * 10 + (*next).value;
            next = (*next).p_next as *const Link;
        }
        sum
    }
}

fn info(kind: u32, mode: &Link) -> u32 {
    let call: unsafe extern "C" fn(*const Head) -> u32 = walk;
    let mut head = Head { kind, p_next: std::ptr::null() };
    head.p_next = std::ptr::from_ref(mode).cast();
    unsafe { call(&head) }
}

fn both(chain: &mut Chain, hint: &mut Hint) -> *const c_void {
    let tail = chain.link(true, std::ptr::null());
    hint.link(tail)
}

struct Device {
    chain: Chain,
    hint: Hint,
}

fn noise(n: u32) -> u32 {
    let other = Link { kind: n, p_next: std::ptr::null(), value: n };
    other.kind + other.value
}

fn main() {
    let call: unsafe extern "C" fn(*const Head) -> u32 = walk;
    let mut chain = Chain { features: Link { kind: 2, p_next: std::ptr::null(), value: 0 } };
    let mut hint = Hint(Link { kind: 3, p_next: std::ptr::null(), value: 5 });
    let tail = chain.link(true, std::ptr::null());
    let tail = hint.link(tail);
    let head = Head { kind: 1, p_next: tail };
    println!("{}", unsafe { call(&head) });
    println!("{} {}", chain.features.value, hint.0.value);
    let which = Link { kind: 4, p_next: std::ptr::null(), value: 6 };
    println!("{} {}", info(7, &which), which.value);
    let mut device = Device {
        chain: Chain { features: Link { kind: 5, p_next: std::ptr::null(), value: 1 } },
        hint: Hint(Link { kind: 6, p_next: std::ptr::null(), value: 2 }),
    };
    let head = Head { kind: 9, p_next: both(&mut device.chain, &mut device.hint) };
    println!("{}", noise(40));
    println!("{}", unsafe { call(&head) });
    println!("{}", device.chain.features.value);
}
