//! A program that depends on two versions of one crate, one of them renamed. rustc prints the types
//! of both as `shapes::Size`: that is the one the program calls `shapes`.
use shapes::{Round, Size};

struct Board {
    size: Size,
    marks: Vec<Round>,
}

fn doubled(size: Size) -> Size {
    let Size { wide, high } = size;
    Size { wide: wide * 2, high: high * 2 }
}

fn widest(marks: &[Round]) -> Option<Round> {
    let mut best: Option<Round> = None;
    for mark in marks {
        if best.is_none_or(|b| b.across < mark.across) {
            best = Some(*mark);
        }
    }
    best
}

/// Uses the types of both, which rustc prints alike: a value of the one made from a field of the
/// other, and a method of each with the same name and another answer.
fn carried_over() -> (u32, u32) {
    let old = old_shapes::unit();
    let new = Size { wide: old.wide + 4, high: 3 };
    (old.area(), new.area())
}

struct Pair {
    old: old_shapes::Size,
    new: Size,
}

/// The same through a list, a closure, an `Option`, a struct, a match and an assignment.
fn held() -> (u32, u32, u32) {
    let mut olds = Vec::new();
    olds.push(old_shapes::unit());
    olds.push(old_shapes::Size { wide: 5 });
    let news = vec![Size { wide: 2, high: 7 }];
    let sum: u32 = olds.iter().map(|s| s.area()).sum();
    let first = olds.first().copied();
    let pair = Pair { old: olds[1], new: news[0] };
    let mut last = pair.old;
    if pair.new.area() > 3 {
        last = old_shapes::unit();
    }
    let found = match first {
        Some(s) => s.area() + last.wide,
        None => 0,
    };
    (sum, found, pair.old.area() + pair.new.area())
}

fn main() {
    let board = Board { size: doubled(Size { wide: 3, high: 4 }), marks: vec![Round { across: 2 }, Round { across: 9 }] };
    println!("{:?} {}", board.size, board.size.area());
    println!("{:?}", widest(&board.marks));
    println!("{}", geom::measure());
    println!("{}", old_shapes::unit().area());
    println!("{:?}", carried_over());
    println!("{:?}", held());
}
