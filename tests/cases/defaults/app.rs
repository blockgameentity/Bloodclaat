//! Implements a trait of another crate, leaving its defaults to it.

use base::{Named, Report};

struct Short(u32);

impl Named for Short {
    fn name(&self) -> String {
        format!("s{}", self.0)
    }
}

impl Report for Short {
    fn size(&self) -> u32 {
        self.0
    }
}

struct Wide;

impl Named for Wide {
    fn name(&self) -> String {
        "wide".to_string()
    }
}

impl Report for Wide {
    const WIDTH: u32 = 80;

    fn size(&self) -> u32 {
        1
    }

    fn lines(&self, n: u32) -> String {
        format!("own {n}")
    }
}

fn show<R: Report>(r: &R) -> String {
    format!("{} {} {}", r.line(), r.lines(2), r.width().0)
}

pub fn run() -> String {
    format!("{}\n{}\n{}\n", show(&Short(3)), show(&Wide), Short(4).line())
}
