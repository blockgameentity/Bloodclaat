use litemap::{LiteMap, Store};
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Key([u8; 2]);

#[derive(Debug, Clone, PartialEq)]
struct Value(Vec<String>);

struct Short<T>(Vec<T>);

impl<T> std::ops::Deref for Short<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<K, V> Store<K, V> for Short<(K, V)> {
    fn lm_len(&self) -> usize {
        self.len()
    }
    fn lm_get(&self, index: usize) -> Option<(&K, &V)> {
        self.get(index).map(|elt| (&elt.0, &elt.1))
    }
    fn lm_binary_search_by<F>(&self, mut cmp: F) -> Result<usize, usize>
    where
        F: FnMut(&K) -> Ordering,
    {
        self.binary_search_by(|(k, _)| cmp(k))
    }
}

struct Keywords(LiteMap<Key, Value, Short<(Key, Value)>>);

impl Keywords {
    fn get(&self, key: &Key) -> Option<&Value> {
        self.0.get(key)
    }
}

fn main() {
    let value = |s: &str| Value(vec![s.to_string()]);
    let one = Keywords(LiteMap::over(Short(vec![(Key(*b"ca"), value("buddhist"))])));
    let two = Keywords(LiteMap::over(Short(vec![
        (Key(*b"ca"), Value(vec!["islamic".to_string(), "civil".to_string()])),
        (Key(*b"nu"), value("latn")),
    ])));
    for key in [Key(*b"ca"), Key(*b"hc"), Key(*b"nu")] {
        println!("{:?} {:?}", one.get(&key), two.get(&key));
    }
    let plain = LiteMap::<u8, String>::over(vec![(1, "a".to_string()), (3, "c".to_string())]);
    println!("{:?} {:?} {}", plain.get(&3), plain.get(&2), plain.values.lm_len());
}
