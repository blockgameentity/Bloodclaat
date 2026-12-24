//! A second `borrow_mut` of a `RefCell` a struct owns, while the first lives, panics as in Rust.
use std::cell::RefCell;

struct Tally {
    seen: RefCell<Vec<u32>>,
}

fn main() {
    let tally = Tally { seen: RefCell::new(vec![1]) };
    let other = &tally;
    let mut first = tally.seen.borrow_mut();
    first.push(2);
    println!("{}", first.len());
    let mut second = other.seen.borrow_mut();
    second.push(3);
    println!("{}", second.len() + first.len());
}
