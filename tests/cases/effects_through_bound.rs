// A trait method that needs effects, reached through a bound: the generic callers are copied for
// each type, directly, through another generic function and from a generic type's method.
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};

static CALLS: AtomicU32 = AtomicU32::new(0);

trait Source {
    fn take(&self, by: u32) -> u32;
    fn name(&self) -> &'static str;
}

struct Counted {
    left: Cell<u32>,
}

impl Source for Counted {
    fn take(&self, by: u32) -> u32 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        let had = self.left.get();
        self.left.set(had.saturating_sub(by));
        had.min(by)
    }
    fn name(&self) -> &'static str {
        "counted"
    }
}

struct Endless;

impl Source for Endless {
    fn take(&self, by: u32) -> u32 {
        by
    }
    fn name(&self) -> &'static str {
        "endless"
    }
}

fn drain<S: Source>(from: &S) -> u32 {
    let mut sum = 0;
    for _ in 0..3 {
        sum += from.take(2);
    }
    sum
}

fn report<S: Source>(from: &S) -> String {
    let got = drain(from);
    format!("{} gave {got}", from.name())
}

struct Holder<S> {
    held: S,
    asked: u32,
}

impl<S: Source> Holder<S> {
    fn ask(&mut self, by: u32) -> u32 {
        self.asked += 1;
        self.held.take(by)
    }
}

fn main() {
    let a = Counted { left: Cell::new(5) };
    println!("{}", report(&a));
    println!("{}", report(&Endless));
    let mut h = Holder { held: Counted { left: Cell::new(3) }, asked: 0 };
    let mut e = Holder { held: Endless, asked: 0 };
    println!("{} {}", h.ask(2), h.ask(2));
    println!("{} {}", e.ask(7), h.asked + e.asked);
    println!("calls {}", CALLS.load(Ordering::Relaxed));
}
