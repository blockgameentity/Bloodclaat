//! Borrowing a `RefCell` for writing while it is borrowed stops the program.
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let a = Rc::new(RefCell::new(1u32));
    let b = a.clone();
    print!("before ");
    let r = a.borrow();
    *b.borrow_mut() += *r;
    print!("after");
}
