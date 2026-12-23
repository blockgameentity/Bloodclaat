//! A `RefCell` borrowed mutably while already borrowed stops the program.
use std::cell::RefCell;
thread_local! { static LOG: RefCell<Vec<u32>> = RefCell::new(vec![1]); }
fn main() {
    print!("before ");
    LOG.with_borrow(|a| LOG.with_borrow_mut(|b| b.push(a[0])));
    print!("after");
}
