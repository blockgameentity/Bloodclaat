use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

#[derive(PartialEq, Eq, Hash)]
struct Name(String);

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.0
    }
}

struct Pairs<K> {
    of: Vec<(K, u64)>,
}

impl<K: Hash> Hash for Pairs<K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for (key, value) in &self.of {
            key.hash(state);
            value.hash(state);
        }
    }
}

impl<K: PartialEq> PartialEq for Pairs<K> {
    fn eq(&self, other: &Self) -> bool {
        self.of == other.of
    }
}

impl<K: Eq> Eq for Pairs<K> {}

fn main() {
    let mut by_name = HashMap::new();
    by_name.insert(Name("a".to_string()), 1u64);
    println!("{:?} {}", by_name.get(&Name("a".to_string())), by_name.contains_key(&Name("b".to_string())));
    let mut seen = HashSet::new();
    for k in ["x", "y", "x"] {
        seen.insert(Pairs { of: vec![(k.to_string(), 1)] });
    }
    println!("{}", seen.len());
}
