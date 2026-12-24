// A `static` cell of a function, set once and called where it is read.
use std::sync::OnceLock;

static HOOK: OnceLock<fn()> = OnceLock::new();
static NUMBERS: OnceLock<fn() -> (usize, usize)> = OnceLock::new();

fn nothing() {}

fn numbers() -> (usize, usize) {
    (3, 4)
}

fn register(hook: fn(), read: fn() -> (usize, usize)) {
    let _ = HOOK.set(hook);
    let _ = NUMBERS.set(read);
}

fn purge() -> bool {
    match HOOK.get() {
        Some(f) => {
            f();
            true
        }
        None => false,
    }
}

pub fn run() -> String {
    let before = (purge(), NUMBERS.get().map(|f| f()));
    register(nothing, numbers);
    let after = (purge(), NUMBERS.get().map(|f| f()));
    let again = HOOK.set(nothing).is_err();
    format!("{before:?} {after:?} {again}")
}
