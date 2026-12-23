//! Each thread has its own value of a `thread_local!`, whatever it holds.
use std::cell::{Cell, RefCell};
use std::fmt::Write;

thread_local! {
    static SEEN: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static LAST: Cell<Option<u32>> = const { Cell::new(None) };
    static NAMES: RefCell<Option<String>> = RefCell::new(None);
    static BASE: (u32, u32) = (3, 4);
    static HITS: Cell<u32> = const { Cell::new(0) };
}

fn note(n: u32) -> usize {
    HITS.with(|h| h.set(h.get() + 1));
    SEEN.with(|s| {
        s.borrow_mut().push(n);
        s.borrow().len()
    })
}

fn last(n: u32) -> Option<u32> {
    let before = LAST.with(|l| l.replace(Some(n)));
    before
}

fn name(n: u32) -> u32 {
    NAMES.with_borrow_mut(|name| {
        if name.is_none() {
            *name = Some(String::new());
        }
        if let Some(s) = name {
            s.push('x');
        }
    });
    NAMES.with_borrow(|name| name.as_ref().map(|s| s.len() as u32).unwrap_or(0)) + n
}

pub fn run() -> String {
    let mut out = String::new();
    for n in [5, 1, 8] {
        writeln!(out, "{} {:?} {} {}", note(n), last(n), name(n), BASE.with(|b| b.0 + b.1)).unwrap();
    }
    let total = SEEN.try_with(|s| s.borrow().iter().sum::<u32>()).unwrap_or(0);
    writeln!(out, "{total} {} {:?}", HITS.get(), LAST.get()).unwrap();
    SEEN.with_borrow_mut(|s| s.clear());
    writeln!(out, "{}", SEEN.with_borrow(|s| s.len())).unwrap();
    out
}
