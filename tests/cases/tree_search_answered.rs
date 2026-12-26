// What a search through a `BTreeMap` finds, answered as a loan of the map.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
struct Entry {
    size: u32,
    tags: Vec<String>,
}

fn owned_hash<'a>(owned: &'a BTreeMap<String, String>, key: &str) -> Option<&'a String> {
    owned.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v)
}

fn sized(all: &BTreeMap<String, Entry>, least: u32) -> Option<&Entry> {
    all.values().find(|e| e.size >= least)
}

fn main() {
    let mut m = BTreeMap::new();
    m.insert("Ab".to_string(), "1".to_string());
    m.insert("cd".to_string(), "2".to_string());
    println!("{:?} {:?}", owned_hash(&m, "CD"), owned_hash(&m, "x"));
    println!("{}", owned_hash(&m, "aB").is_some_and(|v| *v == "1"));
    if owned_hash(&m, "ab") != Some(&"2".to_string()) {
        println!("{}", owned_hash(&m, "ab").map_or("none", |v| v.as_str()));
    }
    let mut all = BTreeMap::new();
    all.insert("a".to_string(), Entry { size: 1, tags: vec!["x".to_string()] });
    all.insert("b".to_string(), Entry { size: 5, tags: vec!["y".to_string(), "z".to_string()] });
    println!("{:?} {:?}", sized(&all, 2), sized(&all, 9));
    println!("{}", sized(&all, 0).map(|e| e.tags.len()).unwrap_or_default());
}
