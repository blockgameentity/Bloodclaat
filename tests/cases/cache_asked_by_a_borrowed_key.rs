// A map of the crate's own is asked by what its key borrows as, as rustls' LimitedCache.
use std::borrow::Borrow;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

pub struct Limited<K: Clone + Hash + Eq, V> { map: HashMap<K, V>, oldest: VecDeque<K>, max: usize }

impl<K: Eq + Hash + Clone + std::fmt::Debug, V: Default> Limited<K, V> {
    pub fn new(n: usize) -> Self { Self { map: HashMap::with_capacity(n), oldest: VecDeque::with_capacity(n), max: n } }

    pub fn insert(&mut self, k: K, v: V) {
        let new = match self.map.entry(k) {
            Entry::Occupied(mut old) => { old.insert(v); false }
            entry @ Entry::Vacant(_) => { self.oldest.push_back(entry.key().clone()); entry.or_insert(v); true }
        };
        if new && self.oldest.len() > self.max {
            if let Some(k) = self.oldest.pop_front() { self.map.remove(&k); }
        }
    }

    pub fn edit(&mut self, k: K, edit: impl FnOnce(&mut V)) {
        match self.map.entry(k) {
            Entry::Occupied(value) => edit(value.into_mut()),
            entry @ Entry::Vacant(_) => { self.oldest.push_back(entry.key().clone()); edit(entry.or_insert_with(V::default)); }
        }
    }

    pub fn get<Q: Hash + Eq + ?Sized>(&self, k: &Q) -> Option<&V> where K: Borrow<Q> { self.map.get(k) }

    pub fn get_mut<Q: Hash + Eq + ?Sized>(&mut self, k: &Q) -> Option<&mut V> where K: Borrow<Q> { self.map.get_mut(k) }

    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, k: &Q) -> Option<V> where K: Borrow<Q> {
        let v = self.map.remove(k)?;
        if let Some(at) = self.oldest.iter().position(|item| item.borrow() == k) { self.oldest.remove(at); }
        Some(v)
    }
}

pub fn run() -> String {
    let mut c: Limited<Vec<u8>, usize> = Limited::new(3);
    c.insert(b"ab".to_vec(), 1);
    c.insert(b"cd".to_vec(), 2);
    let key: &[u8] = b"ab";
    let one = format!("{:?}", c.get(key));
    if let Some(v) = c.get_mut(key) { *v += 10; }
    let two = format!("{:?}", c.get(key));
    let gone = c.remove(key);
    c.edit(b"cd".to_vec(), |v| *v += 5);
    c.edit(b"ef".to_vec(), |v| *v += 6);
    c.insert(b"cd".to_vec(), 70);
    c.insert(b"gh".to_vec(), 7);
    c.insert(b"ij".to_vec(), 8);
    let mut names: Limited<String, u8> = Limited::new(4);
    names.insert("x".into(), 5);
    let other = names.remove("y");
    format!("{one:?} {two:?} {gone:?} {:?} {:?} {:?} {:?}", c.get(key), [c.get(&b"cd"[..]), c.get(&b"ef"[..]), c.get(&b"gh"[..]), c.get(&b"ij"[..])], names.get("x").copied(), other)
}
