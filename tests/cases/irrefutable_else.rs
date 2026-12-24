//! An `if let` or `match` whose first arm takes every value: what follows is never reached.
#![allow(irrefutable_let_patterns, unreachable_patterns)]

struct Pair {
    a: u32,
    b: u32,
}

fn main() {
    let mut n = 0;
    if let () = () {
        n += 1;
    } else {
        n += 100;
    }
    let sum = if let Pair { a, b } = (Pair { a: 2, b: 3 }) { a + b } else { 0 };
    let word = match () {
        () => "unit",
        _ => "other",
    };
    println!("{n} {sum} {word}");
}
