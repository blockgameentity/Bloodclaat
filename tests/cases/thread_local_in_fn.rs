//! A `thread_local!` declared inside a function is that function's alone, one per thread.
use std::cell::{Cell, RefCell};

fn tick(ms: u64) -> bool {
    thread_local! {
        static LAST_MS: Cell<u64> = const { Cell::new(0) };
    }
    LAST_MS.with(|last| {
        let due = ms >= last.get() + 10;
        if due {
            last.set(ms);
        }
        due
    })
}

fn once(n: u32) -> bool {
    thread_local! {
        static SEEN: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }
    SEEN.with(|seen| {
        let new = !seen.borrow().contains(&n);
        if new {
            seen.borrow_mut().push(n);
        }
        new
    })
}

fn number() -> u32 {
    thread_local!(static NO: Cell<u32> = const { Cell::new(0) });
    NO.set(NO.get() + 1);
    NO.get()
}

pub fn run() -> String {
    let a = [tick(5), tick(12), tick(15), tick(30)];
    let b = [once(1), once(1), once(2)];
    let c = [number(), number()];
    format!("{a:?} {b:?} {c:?}")
}
