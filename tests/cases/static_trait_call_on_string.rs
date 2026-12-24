// A trait method without `self`, of a trait with an associated type, called on a type of std.
trait Factory {
    type Parser: std::fmt::Display;
    fn parser() -> Self::Parser;
}

impl Factory for String {
    type Parser = u32;
    fn parser() -> u32 {
        7
    }
}

fn of<P: Factory>() -> P::Parser {
    P::parser()
}

pub fn run() -> String {
    format!("{} {}", String::parser(), of::<String>())
}
