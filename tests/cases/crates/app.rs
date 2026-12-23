use geom::{Segment, Vertex};

/// A local module with a dependency's name.
pub mod shapes {
    pub fn name() -> u32 {
        99
    }
}

fn corner(v: Vertex) -> i32 {
    v.x - v.y
}

pub fn run() -> String {
    let mut out = String::new();
    for (a, b) in [(1, 9), (8, 2), (-4, -4)] {
        let s = Segment::new(a, b);
        out.push_str(&format!("{} {}\n", s.measure(), corner(s.ends.0)));
    }
    let p = old::Point { x: 6 };
    out.push_str(&format!("{} {} {}\n", p.scaled(), old::name(), old::SIDES));
    out.push_str(&format!("{}\n", shapes::name()));
    out
}
