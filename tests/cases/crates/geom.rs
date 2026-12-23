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
