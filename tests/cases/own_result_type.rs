// A type of the crate by the name of `Result` does not take the place of std's in what is derived.
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Result(i32);

#[derive(Debug)]
enum Kind {
    Good,
    Bad(Result),
}

struct Shown(u32);

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}>", self.0)
    }
}

fn check(x: i32) -> std::result::Result<Result, Result> {
    if x > 0 { Ok(Result(x)) } else { Err(Result(x)) }
}

fn main() {
    println!("{:?} {:?}", Result(3), Kind::Good);
    println!("{:?} {}", Kind::Bad(Result(-1)), Shown(4));
    println!("{:?} {:?}", check(1), check(-1));
}
