// A trait's default methods on an `impl` for a reference, whose methods are plain functions.
use std::fmt::Write;

trait Source: Copy {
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

pub fn run() -> String {
    let mut out = String::new();
    let list: &[u8] = &[1, 2, 3];
    writeln!(out, "{} {} {}", list.size(), list.twice(), list.more(1)).unwrap();
    let text: &str = "ab";
    writeln!(out, "{} {} {}", text.size(), text.twice(), text.more(1)).unwrap();
    out
}
