// The same with the trait in another crate, of which only what is reached is translated.

pub trait Source: Copy {
    fn size(self) -> u64;
    fn twice(self) -> u64 {
        self.size() * 2
    }
    fn more(self, n: u64) -> u64 {
        self.twice() + n
    }
}

impl<'a> Source for &'a [u8] {
    fn size(self) -> u64 {
        self.len() as u64
    }
}

impl<'a> Source for &'a str {
    fn size(self) -> u64 {
        self.len() as u64 + 100
    }
    fn twice(self) -> u64 {
        self.size() * 3
    }
}

use std::fmt::Write;

