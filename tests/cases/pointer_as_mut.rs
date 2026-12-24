//! `p.as_mut()` of a raw pointer, opened by `let else`, `if let` and `match`: the writes go through
//! the pointer, and a null one is left alone.
#[repr(C)]
#[derive(Clone, Copy)]
struct Config {
    bound: u32,
    flags: u32,
}

unsafe fn opened(p: *mut Config) -> u32 {
    let Some(c) = (unsafe { p.as_mut() }) else { return 1 };
    c.flags += 2;
    c.bound = c.flags * 10;
    0
}

unsafe fn if_let(p: *mut u32) {
    if let Some(out) = unsafe { p.as_mut() } {
        *out += 5;
    }
}

unsafe fn matched(p: *mut u32, v: u32) -> bool {
    match unsafe { p.as_mut() } {
        Some(out) => {
            *out = v;
            true
        }
        None => false,
    }
}

fn main() {
    let mut c = Config { bound: 1, flags: 1 };
    let mut n = 0u32;
    unsafe {
        println!("{} {}", opened(&mut c), opened(std::ptr::null_mut()));
        println!("{} {}", c.bound, c.flags);
        if_let(&mut n);
        if_let(std::ptr::null_mut());
        println!("{}", n);
        println!("{} {}", matched(&mut n, 40), matched(std::ptr::null_mut(), 1));
    }
    println!("{}", n);
}
