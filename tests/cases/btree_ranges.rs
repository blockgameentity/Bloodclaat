use std::collections::{BTreeMap, BTreeSet};

pub fn run() -> String {
    let m: BTreeMap<u64, u32> = [(5u64, 50u32), (1, 10), (9, 90), (3, 30), (7, 70)].into_iter().collect();
    let mut out = String::new();
    for (&k, &v) in m.range(..5) { out += &format!("{k}:{v} "); }
    for (k, v) in m.range(3..=7).rev() { out += &format!("{k}:{v} "); }
    let below: Vec<u64> = m.range(..8).filter(|(_, v)| **v > 20).map(|(&k, _)| k).collect();
    let last = m.range(..=6).next_back().map(|(&k, &v)| k + v as u64);
    let first = m.range(4..).next().map(|(k, _)| *k);
    let none = m.range(10..20).count();
    let at = 3u64;
    let tail = m.range(at + 1..).count();
    let s: BTreeSet<i32> = [4, -2, 8, 0].into_iter().collect();
    let mid: Vec<i32> = s.range(-1..8).copied().collect();
    format!("{out}{below:?} {last:?} {first:?} {none} {tail} {mid:?} {}", s.range(..).count())
}
