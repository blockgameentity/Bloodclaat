// Zero bytes of an `Option` of a non-zero number are `None`.
use std::num::{NonZeroU32, NonZeroU8};

fn main() {
    let a: Option<NonZeroU8> = unsafe { std::mem::zeroed() };
    let b: Option<NonZeroU32> = unsafe { std::mem::zeroed() };
    println!("{} {}", a.is_none(), b.is_none());
}
