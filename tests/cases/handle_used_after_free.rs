//@ blood-panics
//! A handle read after its box is gone: undefined in Rust, and Blood stops there.

struct Held {
    number: u64,
}

fn read(p: *const Held) -> u64 {
    // SAFETY: not so the second time.
    unsafe { (*p).number }
}

fn main() {
    let p = Box::into_raw(Box::new(Held { number: 5 }));
    println!("{}", read(p));
    // SAFETY: made above.
    unsafe { drop(Box::from_raw(p)) };
    println!("{}", read(p) > 1 << 62);
}
