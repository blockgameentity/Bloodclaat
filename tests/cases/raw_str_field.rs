#[repr(C)]
struct Object {
    vtable: *const u8,
    area: &'static str,
    calls: u32,
}

fn area(this: *const Object) -> &'static str {
    unsafe { (*this).area }
}

fn missing<const SLOT: usize>(this: *const Object) {
    let area = unsafe { (*this).area };
    println!("{area} {:#x} {}", SLOT * 8, unsafe { (*this).calls });
}

fn main() {
    let layout = std::alloc::Layout::new::<Object>();
    let at = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Object;
    unsafe { *at = Object { vtable: std::ptr::null(), area: "xuser", calls: 3 } };
    missing::<4>(at);
    missing::<9>(at);
    println!("{} {}", area(at), area(at).len());
    unsafe { (*at).area = "xgame, ünïcode" };
    println!("{}", area(at));
    unsafe { std::alloc::dealloc(at as *mut u8, layout) };
}
