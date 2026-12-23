//! `thread_local!` `RefCell`s: borrows read and write one value that lives on between calls.
use std::cell::RefCell;

thread_local! {
    static LOG: RefCell<Vec<u32>> = RefCell::new(vec![1]);
    static NAME: RefCell<String> = const { RefCell::new(String::new()) };
}

fn record(v: u32) -> usize {
    LOG.with_borrow_mut(|log| {
        log.push(v);
        log.len()
    })
}

pub fn run() -> String {
    let a = record(4);
    let b = record(9);
    NAME.with_borrow_mut(|n| n.push_str("ab"));
    let nested = LOG.with_borrow(|x| LOG.with_borrow(|y| x.len() + y.len()));
    let sum: u32 = LOG.with_borrow(|log| log.iter().sum());
    let name = NAME.with_borrow(|n| n.clone());
    format!("{a} {b} {nested} {sum} {name} {:?}", LOG.with_borrow(|l| l.clone()))
}
