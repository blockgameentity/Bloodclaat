use std::cell::Cell;

#[derive(Debug)]
struct State {
    at: Cell<u32>,
    on: Cell<bool>,
}

fn main() {
    let s = State { at: Cell::new(3), on: Cell::new(true) };
    s.at.set(4);
    println!("{s:?}");
    println!("{s:#?}");
}
