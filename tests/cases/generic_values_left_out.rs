// What a copied method hands to a function given as a value; a struct with a slot left empty, of a type
// only a parameter names.
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};
use std::mem::MaybeUninit;

#[derive(Clone, Debug)]
struct Bucket<K, V> {
    hash: usize,
    key: K,
    value: V,
}

struct Keys<K, V> {
    iter: std::vec::IntoIter<Bucket<K, MaybeUninit<V>>>,
}

impl<K, V> Keys<K, V> {
    fn new(entries: Vec<Bucket<K, V>>) -> Self {
        let entries = entries
            .into_iter()
            .map(|Bucket { hash, key, .. }| Bucket { hash, key, value: MaybeUninit::uninit() })
            .collect::<Vec<_>>();
        Self { iter: entries.into_iter() }
    }
}

impl<K, V> Iterator for Keys<K, V> {
    type Item = K;
    fn next(&mut self) -> Option<K> {
        self.iter.next().map(|b| b.key)
    }
}

fn third<A, B, C>(t: (A, B, C)) -> C {
    t.2
}

struct Table<K, V, S> {
    entries: Vec<Bucket<K, V>>,
    build: S,
}

impl<K: Hash + PartialEq, V, S: BuildHasher> Table<K, V, S> {
    fn take_full(&mut self, key: &K) -> Option<(usize, K, V)> {
        let at = self.entries.iter().position(|b| b.key == *key)?;
        let _ = self.build.hash_one(key);
        let b = self.entries.swap_remove(at);
        Some((at, b.key, b.value))
    }

    fn take(&mut self, key: &K) -> Option<V> {
        self.take_full(key).map(third)
    }
}

fn main() {
    let entries = vec![
        Bucket { hash: 1, key: "a", value: 10u32 },
        Bucket { hash: 2, key: "b", value: 20 },
        Bucket { hash: 3, key: "c", value: 30 },
    ];
    let mut keys = Keys::new(entries.clone());
    println!("{:?} {:?}", keys.next(), keys.next());
    let mut t = Table { entries, build: RandomState::new() };
    println!("{:?} {:?}", t.take(&"b"), t.take(&"z"));
    println!("{}", t.entries.len());
    let word = "lent".to_string();
    let mut u = Table { entries: vec![Bucket { hash: 1, key: 7, value: word.as_bytes() }], build: RandomState::new() };
    println!("{:?}", u.take(&7));
}
