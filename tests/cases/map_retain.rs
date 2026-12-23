//! `retain` over maps and sets, the closure changing the values it keeps.
use std::collections::{BTreeMap, HashMap};

pub fn run() -> String {
    let mut tree: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    let mut hash: HashMap<u32, u32> = HashMap::new();
    for n in 0..10 {
        tree.insert(n, vec![n]);
        hash.insert(n, n * 2);
    }
    let mut seen = Vec::new();
    tree.retain(|&k, v| {
        seen.push(k);
        v.push(k + 1);
        k % 3 == 0
    });
    hash.retain(|k, v| {
        if *k > 6 {
            return false;
        }
        *v += 1;
        *v % 3 != 0
    });
    let mut left: Vec<(u32, u32)> = hash.iter().map(|(k, v)| (*k, *v)).collect();
    left.sort();
    hash.retain(|_, v| {
        *v *= 10;
        true
    });
    let total: u32 = hash.values().sum();
    let mut out = format!("{seen:?} {left:?} {total}");
    for (k, v) in &tree {
        out += &format!(" {k}={v:?}");
    }
    out
}
