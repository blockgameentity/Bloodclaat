use base::{invalid, ArrayVisitor, Count, Visitor};
use std::fmt;
use std::marker::PhantomData;

struct Mine(String);

impl Visitor for Mine {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a {}", self.0)
    }
}

pub fn run() -> String {
    let none: ArrayVisitor<[u8; 0]> = ArrayVisitor { marker: PhantomData };
    let two: ArrayVisitor<[u8; 2]> = ArrayVisitor { marker: PhantomData };
    let mut out = format!("{}\n{}\n", invalid(&none), two.refuse());
    out += &format!("{}\n", invalid(&Count(7)));
    out += &format!("{}\n", base::direct(&Count(9)));
    out += &format!("{}\n", invalid(&Mine("letter".to_string())));
    out
}
