//! Struct literals where Blood would read `{` as a block, and branches that fix a type.
#[derive(Clone, Copy)]
struct Size {
    w: u32,
    h: u32,
}

impl Size {
    fn area(self) -> u32 {
        self.w.wrapping_mul(self.h)
    }
}

enum Shape {
    Rect { w: u32 },
    Dot,
}

fn turn(x: u16, n: u32, wide: bool) -> u16 {
    let by_if = x.rotate_left(if wide { 9 } else { u32::MAX });
    let by_match = x.rotate_left(match n {
        0 => 3,
        _ => n,
    });
    by_if ^ by_match
}

pub fn run() -> String {
    let mut out = String::new();
    for n in 0..4u32 {
        match (Shape::Rect { w: n }) {
            Shape::Rect { w } => out.push_str(&format!("rect {}\n", w)),
            Shape::Dot => out.push_str("dot\n"),
        }
        if n == (Size { w: n, h: 1 }).area() {
            out.push_str("same\n");
        } else if (Size { w: 2, h: n }).area() > 3 {
            out.push_str("big\n");
        }
        let mut k = 0;
        while k < (Size { w: n, h: 1 }).area() {
            k += 1;
        }
        for i in 0..(Size { w: 2, h: 1 }).area() {
            out.push_str(&format!("{} {} ", k, i));
        }
        out.push_str(&format!("{} {}\n", turn(4097, n, n > 1), turn(65535, n + 5, false)));
    }
    let _ = Shape::Dot;
    out
}
