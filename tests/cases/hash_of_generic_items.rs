// The hash of a list of a type parameter, written by hand over its items.
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

#[derive(PartialEq, Eq)]
struct Items<T> {
    of: Vec<T>,
}

#[derive(PartialEq, Eq)]
struct Pairs<K, V> {
    of: Vec<(K, V)>,
}

impl<T: Hash> Hash for Items<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.of.len().hash(state);
        for value in &self.of {
            value.hash(state);
        }
    }
}

impl<K: Hash, V: Hash> Hash for Pairs<K, V> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.of.len().hash(state);
        for (key, value) in &self.of {
            key.hash(state);
            value.hash(state);
        }
    }
}

fn items(of: &[&str]) -> Items<String> {
    Items { of: of.iter().map(|s| s.to_string()).collect() }
}

fn pairs(key: u8, value: &str) -> Pairs<u8, String> {
    Pairs { of: vec![(key, value.to_string())] }
}

fn main() {
    let mut seen = HashSet::new();
    println!("{} {}", seen.insert(items(&["a", "b"])), seen.insert(items(&["a", "b"])));
    println!("{} {}", seen.insert(items(&["b", "a"])), seen.len());
    let mut held = HashSet::new();
    println!("{} {}", held.insert(pairs(1, "x")), held.insert(pairs(1, "x")));
    println!("{} {}", held.insert(pairs(2, "x")), held.contains(&pairs(2, "x")));
}
