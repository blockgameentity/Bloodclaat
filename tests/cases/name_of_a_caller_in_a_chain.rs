//! Closures whose parameters or locals go by the name of a local that a later one of the chain captures, or that the loop's body
//! names: each reads the local that Rust reads.
macro_rules! plus_one {
    ($e:expr) => {{
        let x = 1;
        $e + x
    }};
}

fn chain(v: &[u32]) -> Vec<u32> {
    let x = 100;
    v.iter().map(|x| x + 1).map(|y| y * 1000 + x).collect()
}

fn filtered(v: &[u32]) -> Vec<u32> {
    let x = 4;
    v.iter().map(|x| x * 2).filter(|z| *z != x).collect()
}

fn numbered(v: &[usize]) -> usize {
    let n = 2;
    v.iter().enumerate().map(|(n, x)| n * x).filter(|m| *m > n).map(|k| k + n).sum()
}

fn looped(v: &[u32]) -> Vec<u32> {
    let x = 7;
    let mut out = Vec::new();
    for y in v.iter().map(|x| x * 2).filter(|z| *z != x) {
        out.push(y + x);
    }
    for (x, y) in v.iter().map(|x| (x + 5, x)) {
        out.push(y * 10 + x);
    }
    out
}

fn ends(v: &[u32]) -> (u32, u32, bool, bool, Option<usize>, Option<u32>) {
    let acc = 5;
    let x = 3;
    let mut sum = 0;
    v.iter().map(|x| x + 1).for_each(|y| sum += y * x);
    (
        v.iter().map(|acc| acc + 1).fold(0, |a, b| a * acc + b),
        sum,
        v.iter().map(|x| x * 3).any(|y| y == x),
        v.iter().map(|x| x * 3).all(|y| y > x),
        v.iter().map(|x| x * 2).position(|y| y == x + 1),
        v.iter().map(|x| x * 2).find(|y| *y > x),
    )
}

fn inside(v: &[u32]) -> Vec<u32> {
    let t = 1000;
    v.iter()
        .map(|a| {
            let t = a * 2;
            let a = t + 1;
            a * t
        })
        .map(|b| b + t)
        .collect()
}

fn pairs(v: &[(u32, u32)]) -> Vec<u32> {
    let (x, y) = (10, 20);
    v.iter().map(|(x, y)| x * y).map(|p| p + x).filter(|q| *q != y).collect()
}

fn nested(v: &[u32]) -> Vec<u32> {
    let x = 50;
    v.iter().map(|x| (0..*x).map(|x| x + 1).map(|y| y * x).sum::<u32>()).map(|s| s + x).collect()
}

fn flat(v: &[u32]) -> Vec<u32> {
    let n = 9;
    v.iter().flat_map(|n| (0..2).map(move |k| k + n)).map(|m| m * 10 + n).collect()
}

fn held(v: &[u32]) -> Vec<u32> {
    let x = 30;
    let it = v.iter().map(|y| y + x);
    let x = 2;
    it.map(|z| z * x).collect()
}

fn called(v: u32) -> u32 {
    let x = 40;
    let add = |y: u32| y + x;
    let x = 3;
    add(v) * x + add(x)
}

fn in_macro(v: &[u32]) -> (u32, Vec<u32>) {
    let x = 70;
    (plus_one!(x), v.iter().map(|y| plus_one!(y * x)).map(|z| plus_one!(z) + x).collect())
}

fn options(v: Option<u32>) -> Option<u32> {
    let w = 10;
    v.map(|w| w + 1).and_then(|u| u.checked_sub(1).map(|w| w * 2).map(|q| q + w))
}

fn or_else(v: &[u32], first: Option<u32>) -> Vec<u32> {
    let x = 3;
    let Some(y) = first else {
        return v.iter().map(|x| x + 1).map(|z| z * 10 + x).collect();
    };
    vec![y, x]
}

fn grown(v: &[u32]) -> u32 {
    let mut x = 5;
    x += v.iter().map(|x| x * 2).sum::<u32>();
    let mut all = vec![x];
    all.extend(v.iter().map(|all| all + 1).filter(|n| *n > x - 21));
    x + all.len() as u32
}

/// Nothing collides here: a later `let` hides an earlier one, as written.
fn hidden(v: &[u32]) -> u32 {
    let x = v.len() as u32;
    let x = x + 1;
    let x = Some(x).map(|x| x * 2).unwrap_or(0);
    x + 1
}

fn main() {
    let v = [1, 2, 3, 4];
    println!("{:?} {:?} {} {:?}", chain(&v), filtered(&v), numbered(&[1, 2, 3, 4]), looped(&v));
    println!("{:?}", ends(&v));
    println!("{:?} {:?} {:?} {:?}", inside(&v), pairs(&[(1, 2), (2, 5), (3, 4)]), nested(&v), flat(&v));
    println!("{:?} {} {:?} {:?} {:?}", held(&v), called(6), in_macro(&v), options(Some(4)), options(None));
    println!("{:?} {:?} {} {}", or_else(&v, None), or_else(&v, Some(1)), grown(&v), hidden(&v));
}
