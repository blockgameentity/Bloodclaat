pub use shapes::parts::Point as Vertex;
use shapes::{Kind, Pair};
pub use shapes::alloc::Global;

pub fn reserve(n: i32) -> Global {
    let g = Global { used: n };
    Global { used: shapes::alloc::take(g) }
}

/// A module named like the dependency.
pub mod shapes_local {
    pub fn offset() -> i32 {
        1000
    }
}

pub struct Segment {
    pub ends: Pair,
    pub kind: Kind,
}

impl Segment {
    pub fn new(a: i32, b: i32) -> Segment {
        let kind = if a > b { Kind::Flat } else { Kind::Round { radius: b - a } };
        Segment { ends: (Vertex::new(a, b), Vertex::from(5u8)), kind }
    }

    pub fn measure(&self) -> i32 {
        let base = self.ends.0.sum() + self.ends.1.sum() + Vertex::UNIT + shapes_local::offset();
        match self.kind {
            Kind::Flat => base,
            Kind::Round { radius } => base + radius * 3,
        }
    }
}

/// A closure named inside a generic function, which captures what its parameters are typed by.
pub fn first_match<T: Clone + PartialEq>(items: Vec<T>, wanted: T) -> usize {
    let hit = |i: usize| items[i] == wanted;
    let mut i = 0;
    while i < items.len() && !hit(i) {
        i += 1;
    }
    i
}

/// Two implementations written by one macro call share their source lines.
pub trait Width {
    const DIGITS: u32;
}

pub struct Narrow;
pub struct Broad;

macro_rules! widths {
    ($a:ident, $b:ident) => {
        impl Width for $a {
            const DIGITS: u32 = 3;
        }
        impl Width for $b {
            const DIGITS: u32 = 20;
        }
    };
}

widths!(Narrow, Broad);

#[derive(Clone, Copy)]
pub struct Counter {
    pub n: u32,
}

impl Counter {
    pub fn apply(self, f: fn(Self) -> u32) -> u32 {
        f(self)
    }
}

fn double(c: Counter) -> u32 {
    c.n * 2
}

pub fn digits() -> (u32, u32, u32) {
    (Narrow::DIGITS, Broad::DIGITS, Counter { n: 8 }.apply(double))
}
