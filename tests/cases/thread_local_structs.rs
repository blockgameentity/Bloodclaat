// A thread-local struct of cells, lent out and held on to, as `tracing`'s dispatch state is.

use std::cell::{Cell, RefCell};
use std::thread;

struct State {
    default: RefCell<Option<u32>>,
    can_enter: Cell<bool>,
    depth: Cell<u32>,
}

struct Entered<'a>(&'a State);

impl State {
    fn enter(&self) -> Option<Entered<'_>> {
        if self.can_enter.replace(false) { Some(Entered(self)) } else { None }
    }
}

impl<'a> Entered<'a> {
    fn current(&self) -> u32 {
        self.0.depth.set(self.0.depth.get() + 1);
        *self.0.default.borrow_mut().get_or_insert(100)
    }
}

impl Drop for Entered<'_> {
    fn drop(&mut self) {
        self.0.can_enter.set(true);
    }
}

thread_local! {
    static STATE: State = const {
        State { default: RefCell::new(None), can_enter: Cell::new(true), depth: Cell::new(0) }
    };
}

fn nested() -> String {
    STATE.with(|state| {
        let outer = state.enter();
        let inner = state.enter();
        let said = format!("{} {}", outer.is_some(), inner.is_some());
        said
    })
}

fn current() -> u32 {
    STATE
        .try_with(|state| {
            if let Some(entered) = state.enter() {
                return entered.current();
            }
            0
        })
        .unwrap_or(1)
}

fn set(value: u32) -> Option<u32> {
    STATE.try_with(|state| state.default.replace(Some(value))).ok().flatten()
}

fn main() {
    let mut out = String::new();
    out += &format!("{}\n", nested());
    out += &format!("{}\n", current());
    out += &format!("{:?}\n", set(7));
    out += &format!("{} {}\n", current(), current());
    let other = thread::spawn(|| format!("{} {:?}", current(), set(8)));
    out += &format!("{}\n", other.join().unwrap());
    out += &format!("{} {}\n", current(), STATE.with(|state| state.depth.get()));
    print!("{out}");
}
