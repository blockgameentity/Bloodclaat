//! Each spawned thread starts its thread-locals over, and what it made is let go when it ends.
use std::cell::{Cell, RefCell};
use std::thread;

thread_local! {
    static COUNT: Cell<u64> = Cell::new(10);
    static NAMES: RefCell<Vec<String>> = RefCell::new(Vec::new());
}

fn visit(i: u64) -> (u64, usize) {
    COUNT.with(|c| c.set(c.get() + i));
    NAMES.with(|n| n.borrow_mut().push(format!("thread {i}")));
    (COUNT.with(|c| c.get()), NAMES.with(|n| n.borrow().len()))
}

fn main() {
    println!("{:?}", visit(1));
    for i in 2..200u64 {
        let (count, names) = thread::spawn(move || visit(i)).join().unwrap();
        assert!(count == 10 + i && names == 1);
    }
    let pair = (thread::spawn(|| visit(5)), thread::spawn(|| visit(7)));
    println!("{:?} {:?}", pair.0.join().unwrap(), pair.1.join().unwrap());
    println!("{:?}", visit(2));
}
