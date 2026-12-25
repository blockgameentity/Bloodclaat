use std::cell::Cell;

struct State {
    count: Cell<u32>,
    flags: Cell<u8>,
}

struct Parser {
    state: State,
}

impl Parser {
    fn state(&self) -> &State {
        &self.state
    }

    fn next(&self) -> u32 {
        let i = self.state().count.get();
        self.state().count.set(i + 1);
        i
    }

    fn swap(&self, to: u8) -> u8 {
        self.state().flags.replace(to)
    }
}

fn main() {
    let p = Parser { state: State { count: Cell::new(0), flags: Cell::new(3) } };
    let (a, b) = (p.next(), p.next());
    println!("{a} {b} {}", p.state().count.get());
    let old = p.swap(5);
    println!("{old} {}", p.state().flags.take());
    println!("{}", p.state().flags.get());
}
