#[derive(Clone, Copy)]
enum Term {
    Const(u32),
    Value(u8),
}

struct Words {
    list: Vec<Term>,
}

fn address(words: &Words) -> Option<(u8, u32)> {
    if let [Term::Value(lo), Term::Const(w)] = *words.list.as_slice() {
        return Some((lo, w));
    }
    let all: &[Term] = &words.list;
    let [first, Term::Const(a), Term::Const(b)] = *all else {
        return None;
    };
    let low = match first {
        Term::Const(c) => c as u8,
        Term::Value(v) => v,
    };
    Some((low, a * 100 + b))
}

fn half(planes: [Option<(u64, u32)>; 2]) -> u64 {
    let [Some((w, h)), Some((v, _))] = planes else { return 0 };
    w * 10 + u64::from(h) + v
}

fn main() {
    let lists = [
        vec![Term::Value(3), Term::Const(9)],
        vec![Term::Const(1), Term::Const(2), Term::Const(3)],
        vec![Term::Value(7), Term::Value(2), Term::Const(3)],
        vec![],
    ];
    for list in &lists {
        println!("{:?}", address(&Words { list: list.clone() }));
    }
    println!("{} {}", half([Some((4, 5)), Some((6, 7))]), half([Some((1, 2)), None]));
}
