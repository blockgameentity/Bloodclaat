// A thread-local array in an UnsafeCell, reached by the address `get` answers: each thread has its own.
use std::cell::UnsafeCell;

const SLOTS: usize = 8;

thread_local! {
    static OWN: UnsafeCell<[usize; SLOTS]> = const { UnsafeCell::new([0; SLOTS]) };
}

fn slots() -> *mut usize {
    OWN.with(|s| s.get().cast())
}

fn bump(at: usize, by: usize) -> usize {
    let p = slots();
    unsafe {
        *p.add(at) += by;
        *p.add(at)
    }
}

fn main() {
    bump(3, 5);
    let other = std::thread::spawn(|| bump(3, 1)).join().unwrap();
    println!("{} {} {}", bump(3, 2), other, bump(0, 9));
}
