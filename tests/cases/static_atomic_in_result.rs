//! `ptr::eq` of a `&'static AtomicU64` answered in an `Err` with a static, and a call on it.
use std::sync::atomic::{AtomicU64, Ordering};
static CONTENT: AtomicU64 = AtomicU64::new(0);
static MEANING: AtomicU64 = AtomicU64::new(0);
fn check(n: u32) -> Result<(), &'static AtomicU64> {
    if n == 1 { return Err(&CONTENT); }
    if n == 2 { return Err(&MEANING); }
    Ok(())
}
fn main() {
    for n in 0..3 {
        match check(n) {
            Ok(()) => println!("ok"),
            Err(why) => {
                if n > 0 && std::ptr::eq(why, &CONTENT) { println!("content"); }
                why.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    println!("{} {}", CONTENT.load(Ordering::Relaxed), MEANING.load(Ordering::Relaxed));
}
