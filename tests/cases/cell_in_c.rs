//@ gap: its field `now` is an `UnsafeCell`
//! C finds the value of an `UnsafeCell` in its place in a `repr(C)` struct: its address is not put there instead.
use std::cell::UnsafeCell;

#[repr(C)]
pub struct Meter {
    kind: u32,
    now: UnsafeCell<u32>,
    most: u64,
}

fn main() {
    let meter = Box::into_raw(Box::new(Meter { kind: 1, now: UnsafeCell::new(2), most: 9 }));
    let words = meter as *const u32;
    unsafe {
        *(*meter).now.get() += 5;
        println!("{} {} {}", *words, *words.add(1), *(words.add(2) as *const u64));
        println!("{} {}", (*meter).most, std::mem::size_of::<Meter>());
        drop(Box::from_raw(meter));
    }
}
