//! A `thread_local!` closure may return early, and `try_with` answers as `with` does.
use std::cell::{Cell, RefCell};

thread_local! {
    static SLOT: Cell<u16> = const { Cell::new(u16::MAX) };
    static IN_FENCE: Cell<bool> = const { Cell::new(false) };
    static NAMES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static BASE: (u32, u32) = (3, 4);
    static LAST: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
}

fn slot(next: u16) -> u16 {
    SLOT.with(|slot| {
        if slot.get() != u16::MAX {
            return slot.get();
        }
        slot.set(next);
        next + 1
    })
}

fn name(n: u32) -> usize {
    NAMES.with(|names| {
        if names.borrow().contains(&n) {
            return 0;
        }
        names.borrow_mut().push(n);
        names.borrow().len()
    })
}

fn seen(n: u32) -> (bool, u32) {
    let same = LAST.with(|l| l.get() == (n, 1));
    LAST.with(|l| l.set((n, 1)));
    (same, LAST.with(|l| l.get().0))
}

fn base(n: u32) -> u32 {
    BASE.with(|b| {
        if n > b.0 {
            return n - b.0;
        }
        b.1 + n
    })
}

pub fn run() -> String {
    let before = IN_FENCE.try_with(|f| f.replace(true)).unwrap_or(true);
    let after = IN_FENCE.try_with(|f| f.get()).unwrap_or(false);
    let a = [slot(7), slot(9)];
    let b = [name(5), name(5), name(2)];
    let c = [base(1), base(10)];
    let d = [seen(4), seen(4), seen(6)];
    format!("{before} {after} {a:?} {b:?} {c:?} {d:?}")
}
