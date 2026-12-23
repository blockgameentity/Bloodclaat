// A thread-local array of `Cell`s, read and written by index, each thread its own.
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
const N: usize = 3;
thread_local! {
    static HERE: [Cell<u32>; N] = const { [const { Cell::new(0) }; N] };
    static SEEN: RefCell<HashSet<(u64, u64)>> = RefCell::new(HashSet::default());
    static STATE: RefCell<(u64, Vec<u64>)> = RefCell::new((u64::MAX, Vec::new()));
}
fn bump(i: usize) {
    HERE.with(|h| h[i].set(h[i].get() + 1));
}
fn total() -> u32 {
    let all: [u32; N] = HERE.with(|h| std::array::from_fn(|i| h[i].replace(0)));
    all.iter().sum()
}
fn main() {
    bump(1);
    bump(1);
    bump(2);
    std::thread::spawn(|| { bump(0); println!("thread {}", total()); }).join().unwrap();
    println!("{}", total());
    println!("{}", total());
    println!("{}", SEEN.with(|s| s.borrow_mut().insert((1, 2))));
    println!("{}", SEEN.with(|s| s.borrow_mut().insert((1, 2))));
    STATE.with(|s| s.borrow_mut().1.push(5));
    STATE.with_borrow_mut(|s| s.0 = 3);
    println!("{:?}", STATE.with_borrow(|s| s.clone()));
}
