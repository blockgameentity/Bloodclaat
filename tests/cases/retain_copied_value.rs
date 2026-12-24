use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut owners: HashMap<u32, u32> = (0..8).map(|k| (k, k % 3)).collect();
    let mut removed = Vec::new();
    owners.retain(|&k, &mut tid| {
        if tid == 1 {
            removed.push(k);
            false
        } else {
            true
        }
    });
    removed.sort();
    let mut left: Vec<u32> = owners.keys().copied().collect();
    left.sort();
    println!("{removed:?} {left:?}");
    let mut spans: BTreeMap<u64, u64> = BTreeMap::new();
    spans.insert(1, 10);
    spans.insert(2, 3);
    spans.retain(|&b, &mut mut e| {
        e += b;
        e > 6
    });
    println!("{spans:?}");
}
