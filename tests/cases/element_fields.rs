//! A pattern over the last element takes its parts by `ref mut`.
#[derive(Debug)]
struct Run {
    at: u64,
    len: u64,
}

fn pairs(all: &[u64]) -> Vec<(u64, u64)> {
    let mut out: Vec<(u64, u64)> = Vec::new();
    for &a in all {
        match out.last_mut() {
            Some((s, l)) if *s + *l == a => *l += 1,
            _ => out.push((a, 1)),
        }
    }
    out
}

fn runs(all: &[u64]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for &a in all {
        match out.last_mut() {
            Some(Run { at, len }) if *at + *len == a => *len += 1,
            _ => out.push(Run { at: a, len: 1 }),
        }
    }
    if let Some(Run { len, .. }) = out.first_mut() {
        *len += 100;
    }
    out
}

pub fn run() -> String {
    let all = [1, 2, 3, 7, 8, 20];
    format!("{:?} {:?}", pairs(&all), runs(&all))
}
