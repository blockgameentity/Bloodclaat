// `as_ref` of a raw pointer: `None` for null, else what is there.
#[derive(Clone, Copy)]
#[repr(C)]
struct Desc {
    width: u32,
    height: u32,
    flags: u64,
}

unsafe fn area(desc: *const Desc) -> u64 {
    let Some(&d) = (unsafe { desc.as_ref() }) else {
        return 0;
    };
    u64::from(d.width) * u64::from(d.height) + d.flags
}

unsafe fn first(p: *const u32) -> u32 {
    unsafe { p.as_ref() }.copied().unwrap_or(7)
}

fn main() {
    let d = Desc { width: 3, height: 4, flags: 1 };
    let n = 9u32;
    unsafe {
        println!("{}", area(&d));
        println!("{}", area(std::ptr::null()));
        println!("{} {}", first(&n), first(std::ptr::null()));
    }
}
