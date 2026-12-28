//@ gap: `map` of a lent `Result` whose error is a lock
//! `as_ref().map(..)` of a `Result` that keeps its error in a `Mutex`: the lock is handed on lent.
use std::sync::Mutex;

fn main() {
    let good: Result<u32, Mutex<String>> = "12".parse::<u32>().map_err(|e| Mutex::new(e.to_string()));
    println!("{:?}", good.as_ref().map(|n| n + 1).is_ok());
    let more = good.as_ref().map(|n| n + 1);
    if let Ok(n) = more {
        println!("{n}");
    }
}
