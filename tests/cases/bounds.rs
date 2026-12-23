use std::fmt::Write;
use std::num::NonZeroI32;
use std::ops::Bound;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Signal(NonZeroI32);

impl Signal {
    pub const HUP: Self = Self(NonZeroI32::new(1).unwrap());
    pub const INT: Self = Self(NonZeroI32::new(2).unwrap());

    fn name(self) -> &'static str {
        match self {
            Self::HUP => "hup",
            Self::INT => "int",
            _ => "other",
        }
    }
}

fn start(b: Bound<u32>) -> u32 {
    match b {
        Bound::Included(n) => n,
        Bound::Excluded(n) => n + 1,
        Bound::Unbounded => 0,
    }
}

fn open(b: Bound<u32>) -> bool {
    matches!(b, Bound::Excluded(_))
}

struct Flags;

impl Flags {
    fn find(name: &str) -> u32 {
        mod values {
            pub const FIRST: &str = "a";
            pub const ONE: u32 = 1 << 4;
        }
        if name == values::FIRST { values::ONE } else { 0 }
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for b in [Bound::Included(3), Bound::Excluded(3), Bound::Unbounded] {
        writeln!(out, "{} {}", start(b), open(b)).unwrap();
    }
    for n in [1, 2, 3] {
        writeln!(out, "{}", Signal(NonZeroI32::new(n).unwrap()).name()).unwrap();
    }
    writeln!(out, "{} {}", Flags::find("a"), Flags::find("b")).unwrap();
    out
}
