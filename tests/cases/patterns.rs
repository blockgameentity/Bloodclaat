#[derive(Clone, Copy)]
pub enum Op {
    Push(u64),
    Add { a: u64, b: u64 },
    Halt,
}

#[derive(Clone, Copy)]
pub struct P {
    pub x: u64,
    pub y: u64,
}

fn classify(op: Op) -> u64 {
    match op {
        Op::Push(n @ 1..=9) => n,
        Op::Push(10..=19 | 30) => 100,
        Op::Push(n) if n > 50 => 200 + n,
        Op::Push(_) => 300,
        Op::Add { a: 0, b: x } | Op::Add { a: x, b: 0 } => x,
        Op::Add { a, b: b @ (1 | 2) } => a * 10 + b,
        Op::Add { .. } => 400,
        all @ Op::Halt => inner(all),
    }
}

fn inner(op: Op) -> u64 {
    if let Op::Halt = op { 7 } else { 8 }
}

fn slices(v: &[u64]) -> u64 {
    match v {
        [] => 1,
        [a] => 10 + *a,
        [0, .., b] => 100 + *b,
        [a, rest @ .., b] => *a * 1000 + *b * 100 + rest.len() as u64,
    }
}

fn array(a: [u8; 4]) -> u64 {
    let [w, x, .., z] = a;
    w as u64 * 100 + x as u64 * 10 + z as u64
}

fn ref_mut(mut p: P, o: Option<u64>) -> u64 {
    match p {
        P { ref mut x, y } => *x += y,
    }
    let P { x: ref mut left, .. } = p;
    *left *= 2;
    p.x * 1000 + o.unwrap_or(0)
}

fn edges(v: &[(u64, u64)], o: Option<u64>) -> u64 {
    let first = if let [(a, 1..=5), ..] = v { *a } else { 99 };
    let inside = matches!(o, Some(2 | 4..=6));
    let big = if let Some(n @ 10..) = o { n } else { 0 };
    let whole = match o {
        Some(n @ (1 | 2)) if n > 1 => n,
        Some(0..=1) => 50,
        _ => 60,
    };
    first * 1000000 + inside as u64 * 100000 + big * 100 + whole
}

fn lets(o: Option<u64>) -> u64 {
    let Some(v @ 3..) = o else { return 0 };
    v
}

pub fn run() -> String {
    let mut out = String::new();
    for op in [
        Op::Push(5),
        Op::Push(15),
        Op::Push(30),
        Op::Push(60),
        Op::Push(0),
        Op::Add { a: 0, b: 4 },
        Op::Add { a: 3, b: 0 },
        Op::Add { a: 3, b: 2 },
        Op::Add { a: 3, b: 3 },
        Op::Halt,
    ] {
        out.push_str(&format!("{} ", classify(op)));
    }
    out.push_str(&format!("| {} {} {} {} ", slices(&[]), slices(&[2]), slices(&[0, 1, 9]), slices(&[3, 1, 2, 4])));
    out.push_str(&format!("| {} {} ", array([1, 2, 3, 4]), ref_mut(P { x: 1, y: 2 }, Some(4))));
    out.push_str(&format!("| {} {} {} ", edges(&[(7, 2)], Some(2)), edges(&[(7, 9)], Some(12)), edges(&[], None)));
    out.push_str(&format!("| {} {} {}", lets(None), lets(Some(2)), lets(Some(5))));
    out
}
