//! Closures whose lifted names are also those of functions and constants of the module, and two that
//! would be named alike by different functions.
#![allow(non_upper_case_globals)]

const total_step: u32 = 100;

fn rearm(by: u32) -> u32 {
    let base = by + 1;
    let exposed = |x: u32| x + base;
    exposed(1) + exposed(2) + rearm_exposed(by)
}

fn rearm_exposed(by: u32) -> u32 {
    by * 1000
}

fn total(by: u32) -> u32 {
    let step = |x: u32| x * by;
    step(3) + total_step
}

fn a(by: u32) -> u32 {
    let b_c = |x: u32| x + by;
    b_c(1)
}

fn a_b(by: u32) -> u32 {
    let c = |x: u32| x * by;
    c(5)
}

struct Pool {
    size: u32,
}

impl Pool {
    fn take(&self) -> u32 {
        let one = |x: u32| x + self.size;
        one(1)
    }
}

#[allow(non_snake_case)]
fn Pool_take_one() -> u32 {
    9
}

fn main() {
    println!("{} {} {} {}", rearm(4), total(2), a(3), a_b(3));
    println!("{} {}", Pool { size: 2 }.take(), Pool_take_one());
}
