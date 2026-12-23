use std::cell::Cell;

thread_local! { static CALLS: Cell<u32> = const { Cell::new(0) }; }

fn name() -> &'static str {
    CALLS.with(|c| c.set(c.get() + 1));
    "x"
}

fn pair() -> (u32, &'static str) {
    CALLS.with(|c| c.set(c.get() + 1));
    (CALLS.with(|c| c.get()), "y")
}

pub fn run() -> String {
    let a = [name(); 3];
    let b = [pair(); 4];
    let c = [Some(name()); 2];
    format!("{} {} {:?} {}", a.len(), b[3].0, c, CALLS.with(|c| c.get()))
}
