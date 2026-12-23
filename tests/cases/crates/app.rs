use geom::{Segment, Vertex};

/// A local module with a dependency's name.
pub mod shapes {
    pub fn name() -> u32 {
        99
    }
}

fn spent() -> i32 {
    let g = geom::reserve(5);
    old_alloc(g)
}

fn old_alloc(g: geom::Global) -> i32 {
    g.used * 100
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
    out.push_str(&format!("{}\n", spent()));
    let v = Vertex::new(3, 4);
    out.push_str(&format!("{} {}\n", v.twice_x(), v.twice_y()));
    out.push_str(&format!("{} {}\n", geom::first_match(vec![4, 5, 6], 6), geom::first_match(vec!['a'], 'z')));
    let (a, b, c) = geom::digits();
    out.push_str(&format!("{a} {b} {c}\n"));
    out
}
