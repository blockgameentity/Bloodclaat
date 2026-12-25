//! A `Copy` key of an own struct dereferenced out of a map's pairs into another map, as clap's
//! `Extensions::update`.

use std::any::TypeId;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    id: TypeId,
}

#[derive(Clone)]
struct Held {
    name: String,
}

struct FlatMap<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

impl<K: PartialEq, V: Clone> FlatMap<K, V> {
    fn insert(&mut self, key: K, value: V) {
        for index in 0..self.keys.len() {
            if self.keys[index] == key {
                self.values[index] = value;
                return;
            }
        }
        self.keys.push(key);
        self.values.push(value);
    }

    fn iter(&self) -> Pairs<'_, K, V> {
        Pairs { keys: self.keys.iter(), values: self.values.iter() }
    }
}

struct Pairs<'a, K, V> {
    keys: std::slice::Iter<'a, K>,
    values: std::slice::Iter<'a, V>,
}

impl<'a, K, V> Iterator for Pairs<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        let k = self.keys.next()?;
        let v = self.values.next()?;
        Some((k, v))
    }
}

struct Extensions {
    extensions: FlatMap<Key, Held>,
}

impl Extensions {
    fn update(&mut self, other: &Self) {
        for (key, value) in other.extensions.iter() {
            self.extensions.insert(*key, value.clone());
        }
    }
}

pub fn run() -> String {
    let mut a = Extensions { extensions: FlatMap { keys: Vec::new(), values: Vec::new() } };
    let mut b = Extensions { extensions: FlatMap { keys: Vec::new(), values: Vec::new() } };
    a.extensions.insert(Key { id: TypeId::of::<u8>() }, Held { name: "a".to_string() });
    b.extensions.insert(Key { id: TypeId::of::<u8>() }, Held { name: "b".to_string() });
    b.extensions.insert(Key { id: TypeId::of::<u16>() }, Held { name: "c".to_string() });
    a.update(&b);
    a.extensions.values.iter().map(|h| h.name.as_str()).collect::<Vec<_>>().join(",")
}
