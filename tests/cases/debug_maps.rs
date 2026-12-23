use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Debug, Default)]
struct Report {
    ranks: BTreeMap<u32, String>,
    seen: BTreeSet<char>,
    one: HashMap<String, Vec<u32>>,
    held: HashSet<u64>,
}

pub fn run() -> String {
    let mut r = Report::default();
    let empty = format!("{r:?}");
    r.ranks.insert(2, "b".to_string());
    r.ranks.insert(1, "a".to_string());
    r.seen.insert('y');
    r.seen.insert('x');
    r.one.insert("k".to_string(), vec![1, 2]);
    r.held.insert(7);
    format!("{empty} | {r:?} | {r:#?} | {:?}", r.ranks)
}
