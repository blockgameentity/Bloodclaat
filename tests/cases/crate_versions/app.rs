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

fn main() {
    let board = Board { size: doubled(Size { wide: 3, high: 4 }), marks: vec![Round { across: 2 }, Round { across: 9 }] };
    println!("{:?} {}", board.size, board.size.area());
    println!("{:?}", widest(&board.marks));
    println!("{}", geom::measure());
    println!("{}", old_shapes::unit().area());
}
