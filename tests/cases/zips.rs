#[derive(Clone, Copy)]
enum Kind { A, B }

struct Arg { k: u32 }

fn check(signature: &[Kind], args: &[Arg]) -> bool {
    if signature.len() != args.len() { return false; }
    for (typ, arg) in signature.iter().copied().zip(args.iter()) {
        let k = match typ { Kind::A => 1, Kind::B => 2 };
        if arg.k != k { return false; }
    }
    true
}

pub fn run() -> String {
    let mut out = String::new();
    out += &format!("{} ", check(&[Kind::A, Kind::B], &[Arg { k: 1 }, Arg { k: 2 }]));
    let spans = [10u32, 20, 30, 40];
    for (c, s) in "ab\u{e9}".chars().zip(spans.iter()) { out += &format!("{c}{s} "); }
    for (s, c) in spans.iter().zip("xy".chars()) { out += &format!("{c}{s} "); }
    for (i, (a, b)) in spans.iter().filter(|x| **x > 10).zip([1, 2, 3, 4, 5]).enumerate() { out += &format!("{i}:{a}/{b} "); }
    for (a, b) in [7, 8].into_iter().zip(spans.iter()) { out += &format!("{a}-{b} "); }
    for (a, b) in "ab".chars().zip("xyz".chars()) { out += &format!("{a}{b} "); }
    let words: Vec<(char, u32)> = "hey".chars().zip([5u32, 6, 7, 8]).collect();
    out += &format!("{words:?}");
    out
}
