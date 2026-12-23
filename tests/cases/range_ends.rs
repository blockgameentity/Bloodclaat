use std::collections::{BTreeMap, BTreeSet};

pub fn run() -> String {
    let mut m: BTreeMap<u64, u32> = BTreeMap::new();
    let mut pairs: BTreeMap<(u32, u64), u32> = BTreeMap::new();
    let mut s: BTreeSet<u32> = BTreeSet::new();
    let mut ps: BTreeSet<(u32, u64)> = BTreeSet::new();
    let keys = [0u64, 1, 2, 7, 100, 101, 4096, 1 << 40, u64::MAX - 1, u64::MAX];
    for (i, k) in keys.iter().enumerate() {
        m.insert(*k, i as u32);
        pairs.insert((i as u32 % 3, *k), i as u32);
        s.insert(i as u32 * 10);
        ps.insert((i as u32 % 3, *k));
    }
    let mut out = String::new();
    for at in [0u64, 1, 3, 100, 5000, 1 << 39, u64::MAX] {
        out += &format!("{:?}{:?}{:?}{:?} ", m.range(..at).next_back(), m.range(..=at).next_back(), m.range(at..).next(), m.range(at..at).next_back());
        out += &format!("{:?}{:?} ", pairs.range((1, 0)..=(1, at)).next_back(), pairs.range((1, at)..).next());
        out += &format!("{:?}{} ", ps.range((2, 0)..(2, at)).next_back(), ps.range((2, at)..).next().is_some());
    }
    out += &format!("{:?}{:?}{:?}", s.range(..55).next_back(), s.range(..).next_back(), pairs.range(..).next_back());
    out
}
