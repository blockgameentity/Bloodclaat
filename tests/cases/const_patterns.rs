use std::fmt::Write;
use std::ops::Bound;

pub const NAME: &str = "a\"b$\n";

fn which(x: &str) -> u32 {
    match x {
        NAME => 1,
        "cd" => 2,
        _ => 3,
    }
}

fn sum([a, b]: [u32; 2], [x, _, y]: [u32; 3]) -> u32 {
    a * 1000 + b * 100 + x * 10 + y
}

fn held(p: (u32, Bound<u32>), q: Bound<u32>) -> String {
    let first = match p {
        (0, Bound::Included(n)) => format!("zero {n}"),
        (k, Bound::Excluded(n)) if k < n => format!("below {k} {n}"),
        (k, _) => format!("other {k}"),
    };
    let second = match q {
        l @ Bound::Included(n) => format!("{n} {}", matches!(l, Bound::Included(_))),
        l => format!("{}", matches!(l, Bound::Unbounded)),
    };
    first + " " + &second
}

pub fn run() -> String {
    let mut out = String::new();
    for x in ["a\"b$\n", "cd", "a"] {
        writeln!(out, "{}", which(x)).unwrap();
    }
    writeln!(out, "{}", sum([1, 2], [3, 4, 5])).unwrap();
    for (k, p, q) in [
        (0, Bound::Included(1), Bound::Included(2)),
        (0, Bound::Excluded(1), Bound::Unbounded),
        (5, Bound::Excluded(1), Bound::Excluded(3)),
        (5, Bound::Unbounded, Bound::Included(4)),
    ] {
        writeln!(out, "{}", held((k, p), q)).unwrap();
    }
    out
}
