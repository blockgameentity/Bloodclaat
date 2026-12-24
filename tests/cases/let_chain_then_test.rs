#[derive(Clone, Copy)]
enum Op {
    Vector { reg: u32, mods: u8 },
    Scalar(u32),
}

fn scalar(o: Op) -> Option<u32> {
    match o {
        Op::Scalar(n) => Some(n),
        _ => None,
    }
}

fn found(a: Op, b: Op, read: &[u32]) -> Vec<u32> {
    let mut out = Vec::new();
    for (mask, entry) in [(a, b), (b, a)] {
        if let (Some(m), Op::Vector { reg, .. }) = (scalar(mask), entry)
            && read.contains(&reg)
        {
            out.push(m + reg);
        }
    }
    out
}

fn halves(v: &[u32]) -> u32 {
    if v.len() > 1
        && let [a, b, ..] = v
        && let l = *a
        && let h = *b
        && (l & 1 == 0 && h == l + 1)
    {
        l + h
    } else {
        0
    }
}

fn main() {
    println!("{:?}", found(Op::Scalar(10), Op::Vector { reg: 2, mods: 0 }, &[2, 3]));
    println!("{:?}", found(Op::Vector { reg: 4, mods: 0 }, Op::Scalar(1), &[2, 3]));
    println!("{} {}", halves(&[4, 5]), halves(&[5, 6]));
    println!("{} {}", paired((4, 5), &[4, 5]), paired((5, 4), &[4, 5]));
}

fn paired(k: (u32, u32), v: &[u32]) -> bool {
    let at = |n: u32| v.iter().position(|&x| x == n).map(|i| i as u32);
    matches!((at(k.0), at(k.1)), (Some(l), Some(h)) if l & 1 == 0 && h == l + 1)
}
