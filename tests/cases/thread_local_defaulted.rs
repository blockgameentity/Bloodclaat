//! A `thread_local!` `RefCell` that starts as `RefCell::default()`, declared in a function as a
//! per-thread memo is: each thread has its own, empty at first.
use std::cell::RefCell;
use std::collections::HashMap;

fn known(hash: &str) -> bool {
    thread_local!(static SEEN: RefCell<HashMap<String, bool>> = RefCell::default());
    if let Some(known) = SEEN.with_borrow(|m| m.get(hash).copied()) {
        return known;
    }
    SEEN.with_borrow_mut(|m| m.insert(hash.to_owned(), true));
    false
}

thread_local! {
    static ORDER: RefCell<Vec<u64>> = RefCell::default();
}

fn main() {
    println!("{} {} {}", known("a"), known("a"), known("b"));
    ORDER.with_borrow_mut(|v| v.push(1));
    std::thread::spawn(|| {
        println!("{}", known("a"));
        ORDER.with_borrow_mut(|v| v.push(2));
        ORDER.with_borrow(|v| println!("{v:?}"));
    })
    .join()
    .unwrap();
    println!("{:?}", ORDER.with_borrow(|v| v.clone()));
}
