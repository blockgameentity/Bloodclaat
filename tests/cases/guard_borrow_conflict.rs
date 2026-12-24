// A `let` keeps the guard it borrows from, so a second borrow before the block ends panics.
use std::cell::RefCell;
use std::rc::Rc;

struct S {
    n: u32,
}

fn main() {
    let v = Rc::new(RefCell::new(S { n: 1 }));
    let w = v.clone();
    let t = &mut *v.borrow_mut();
    t.n = 7;
    println!("{}", t.n);
    let second = w.borrow_mut().n;
    println!("{}", t.n + second);
}
