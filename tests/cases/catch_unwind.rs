//! `catch_unwind` around what does not panic.
use std::panic::{self, AssertUnwindSafe};

fn main() {
    let base = 40u64;
    let got = panic::catch_unwind(|| base + 2);
    println!("{}", got.unwrap());
    let mut seen = Vec::new();
    let done = panic::catch_unwind(AssertUnwindSafe(|| seen.push(base)));
    println!("{} {seen:?}", done.is_ok());
}
