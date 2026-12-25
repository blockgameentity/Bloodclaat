//! A pointer to a boxed struct handed to std functions that only pass it on.

#[repr(C)]
struct Counted {
    table: *const u8,
    bits: u32,
}

fn make(bits: u32) -> *mut Counted {
    Box::into_raw(Box::new(Counted { table: std::ptr::null(), bits }))
}

fn named(this: *mut Counted, wanted: u32) -> Option<*mut Counted> {
    // SAFETY: the object lives.
    (unsafe { (*this).bits } == wanted).then_some(this)
}

fn main() {
    let first = make(3);
    let second = make(4);
    let mut at = named(first, 3).unwrap_or(second);
    let other = std::mem::replace(&mut at, second);
    // SAFETY: both live.
    unsafe {
        (*other).bits += 10;
        println!("{} {} {}", (*first).bits, (*at).bits, named(second, 5).is_none());
        println!("{}", named(first, 3).is_none());
        drop(Box::from_raw(first));
        drop(Box::from_raw(second));
    }
}
