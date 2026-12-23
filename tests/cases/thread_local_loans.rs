//! A shared borrow of a thread-local reads the value where it is, and nests with other readers.
use std::cell::RefCell;

thread_local! {
    static NAMES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

fn size() -> usize {
    NAMES.with_borrow(|n| n.len())
}

fn held() -> usize {
    NAMES.with(|n| n.borrow().iter().count())
}

fn nested() -> usize {
    NAMES.with_borrow(|outer| outer.len() * 100 + size() + held())
}

fn twice() -> u32 {
    NAMES.with(|n| n.borrow().len() as u32 + n.borrow()[0])
}

pub fn run() -> String {
    NAMES.with_borrow_mut(|n| n.extend([5, 6, 7]));
    let a = [size(), held(), nested()];
    let b = twice();
    NAMES.with_borrow_mut(|n| n.push(8));
    format!("{a:?} {b} {} {}", size(), held())
}
