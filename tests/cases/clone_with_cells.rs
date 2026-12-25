use std::cell::{Cell, RefCell};

#[derive(Clone)]
struct Plain {
    count: Cell<u32>,
    name: String,
}

#[derive(Clone)]
struct Scratch {
    limit: u32,
    at: Cell<usize>,
    text: RefCell<String>,
}

fn main() {
    let a = Plain { count: Cell::new(1), name: "a".to_string() };
    let b = a.clone();
    b.count.set(2);
    println!("{} {} {}", a.count.get(), b.count.get(), b.name);
    let s = Scratch { limit: 7, at: Cell::new(3), text: RefCell::new("x".to_string()) };
    let t = s.clone();
    t.at.set(4);
    t.text.borrow_mut().push('y');
    println!("{} {} {}", s.limit, s.at.get(), s.text.borrow());
    println!("{} {} {}", t.limit, t.at.get(), t.text.borrow());
}
