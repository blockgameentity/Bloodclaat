//! The newer version, which the program knows by its own name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub wide: u32,
    pub high: u32,
}

impl Size {
    pub fn area(&self) -> u32 {
        self.wide * self.high
    }
}

/// Only the newer version has this one.
#[derive(Clone, Copy, Debug)]
pub struct Round {
    pub across: u32,
}
