//! Formatting a generic value reached through a reference, and derives over fields `@derive`
//! cannot cover: atomics, and an array in a `Default`.
use std::fmt;

#[derive(Debug)]
pub struct Cell<T> {
    value: Option<T>,
}

pub struct Shown<T>(Cell<T>);

impl<T: fmt::Debug> fmt::Display for Shown<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0.value {
            Some(v) => f.debug_tuple("Cell").field(v).finish(),
            None => f.write_str("Cell(empty)"),
        }
    }
}

#[derive(Default)]
pub struct Parser {
    bytes: [u8; 3],
    seen: u32,
}

pub fn run() -> String {
    let p = Parser::default();
    let full = Shown(Cell { value: Some(7u8) });
    let empty: Shown<u8> = Shown(Cell { value: None });
    format!("{full} {empty} {} {}\n", p.bytes.len(), p.seen)
}
