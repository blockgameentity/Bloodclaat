// A chain whose sides yield tuples, chosen part by part.
use std::collections::{BTreeMap, HashMap};
fn main() {
    let other: HashMap<u32, String> = [(1u32, "a".to_string())].into_iter().collect();
    let masks: BTreeMap<u32, String> = [(3u32, "b".to_string()), (4, "c".to_string())].into_iter().collect();
    let all: Vec<(u32, String)> = other.iter().chain(&masks).map(|(&k, m)| (k, m.clone())).collect();
    println!("{all:?}");
    for (k, m) in other.iter().chain(masks.iter()) { println!("{k} {m}"); }
}
