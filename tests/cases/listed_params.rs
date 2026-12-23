//! Parameters that are only walked: `impl IntoIterator`, a named `I: Iterator`, and the crate's own
//! `FromIterator` and `Extend`, which take one.
use std::collections::BTreeSet;

pub struct Total {
    sum: u64,
    seen: Vec<u64>,
}

impl FromIterator<u64> for Total {
    fn from_iter<I: IntoIterator<Item = u64>>(items: I) -> Self {
        let mut total = Total { sum: 0, seen: Vec::new() };
        total.extend(items);
        total
    }
}

impl Extend<u64> for Total {
    fn extend<I: IntoIterator<Item = u64>>(&mut self, items: I) {
        for x in items {
            self.sum += x;
            self.seen.push(x);
        }
    }
}

fn joined(parts: impl IntoIterator<Item = u64>) -> String {
    let mut out = String::new();
    for p in parts {
        out.push_str(&format!("<{p}>"));
    }
    out
}

fn walk<I: Iterator<Item = u64>>(mut it: I) -> u64 {
    let head = it.next().unwrap_or(7);
    let mut total = head * 100;
    for x in it {
        total += x;
    }
    total
}

fn all<T: std::fmt::Debug + Clone, I: IntoIterator<Item = T>>(items: I) -> Vec<T> {
    items.into_iter().collect()
}

pub fn run() -> String {
    let mut out = String::new();
    let v = vec![3u64, 1, 2];
    out.push_str(&format!("{}\n", joined(v.clone())));
    let set: BTreeSet<u64> = v.iter().copied().collect();
    out.push_str(&format!("{}\n", joined(set)));
    out.push_str(&format!("{}\n", joined([9u64, 8])));
    out.push_str(&format!("{}\n", joined(v.iter().copied())));
    out.push_str(&format!("{}\n", walk(v.clone().into_iter())));
    let empty: Vec<u64> = Vec::new();
    out.push_str(&format!("{}\n", walk(empty.into_iter())));
    out.push_str(&format!("{:?}\n", all(v.clone())));

    let mut t: Total = v.iter().map(|&x| x * 10).collect();
    t.extend(v.iter().copied().skip(1));
    t.extend([5, 6]);
    out.push_str(&format!("{} {:?}\n", t.sum, t.seen));
    let u = Total::from_iter(v);
    out.push_str(&format!("{} {:?}\n", u.sum, u.seen));
    out
}
