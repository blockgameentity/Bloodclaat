use std::fmt::Write;

/// Ordered by its name alone, as a key with a span is: the map keeps the first one.
#[derive(Clone)]
struct Key {
    name: String,
    at: u32,
}

impl PartialEq for Key {
    fn eq(&self, other: &Key) -> bool {
        self.name == other.name
    }
}
impl Eq for Key {}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Key) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Key {
    fn cmp(&self, other: &Key) -> std::cmp::Ordering {
        self.name.cmp(&other.name)
    }
}

mod map {
use std::collections::{btree_map, BTreeMap};

pub struct Map<K, V> {
    map: BTreeMap<K, V>,
}

impl<K: Ord, V> Map<K, V> {
    pub fn new() -> Self {
        Map { map: BTreeMap::new() }
    }

    pub fn listed(&self) -> Vec<(K, V)>
    where
        K: Clone,
        V: Clone,
    {
        self.map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
}

pub enum Entry<'a, K, V> {
    Vacant(VacantEntry<'a, K, V>),
    Occupied(OccupiedEntry<'a, K, V>),
}

pub struct VacantEntry<'a, K, V> {
    vacant: btree_map::VacantEntry<'a, K, V>,
}

pub struct OccupiedEntry<'a, K, V> {
    occupied: btree_map::OccupiedEntry<'a, K, V>,
}

impl<K: Ord, V> Map<K, V> {
    pub fn remove_entry(&mut self, k: &K) -> Option<(K, V)> {
        self.map.remove_entry(k)
    }

    pub fn entry<S: Into<K>>(&mut self, key: S) -> Entry<'_, K, V> {
        match self.map.entry(key.into()) {
            btree_map::Entry::Vacant(vacant) => Entry::Vacant(VacantEntry { vacant }),
            btree_map::Entry::Occupied(occupied) => Entry::Occupied(OccupiedEntry { occupied }),
        }
    }
}

impl<'a, K: Ord, V> Entry<'a, K, V> {
    pub fn key(&self) -> &K {
        match *self {
            Entry::Vacant(ref e) => e.key(),
            Entry::Occupied(ref e) => e.key(),
        }
    }

    pub fn or_insert(self, default: V) -> &'a mut V {
        match self {
            Entry::Vacant(entry) => entry.insert(default),
            Entry::Occupied(entry) => entry.into_mut(),
        }
    }

    pub fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
        match self {
            Entry::Vacant(entry) => entry.insert(default()),
            Entry::Occupied(entry) => entry.into_mut(),
        }
    }
}

impl<'a, K: Ord, V> VacantEntry<'a, K, V> {
    pub fn key(&self) -> &K {
        self.vacant.key()
    }

    pub fn insert(self, value: V) -> &'a mut V {
        self.vacant.insert(value)
    }
}

impl<'a, K: Ord, V> OccupiedEntry<'a, K, V> {
    pub fn key(&self) -> &K {
        self.occupied.key()
    }

    pub fn get(&self) -> &V {
        self.occupied.get()
    }

    pub fn get_mut(&mut self) -> &mut V {
        self.occupied.get_mut()
    }

    pub fn into_mut(self) -> &'a mut V {
        self.occupied.into_mut()
    }

    pub fn insert(&mut self, value: V) -> V {
        self.occupied.insert(value)
    }

    pub fn remove(self) -> V {
        self.occupied.remove()
    }
}

}

use map::{Entry, Map};

fn key(name: &str, at: u32) -> Key {
    Key { name: name.to_string(), at }
}

/// Every way the entry is matched on where it is made.
fn put(out: &mut String, table: &mut Map<Key, Vec<u32>>, name: &str, at: u32) {
    match table.entry(key(name, at)) {
        Entry::Vacant(entry) => {
            let _ = writeln!(out, "new {} {}", entry.key().name, entry.key().at);
            entry.insert(vec![at]);
        }
        Entry::Occupied(mut entry) => {
            let _ = writeln!(out, "old {} {} {:?}", entry.key().name, entry.key().at, entry.get());
            entry.get_mut().push(at);
        }
    }
}

fn run_it(out: &mut String) {
    let mut table: Map<Key, Vec<u32>> = Map::new();
    let mut other: Map<Key, Vec<u32>> = Map::new();
    put(out, &mut other, "r", 10);
    put(out, &mut other, "r", 11);
    for name in ["r", "r"] {
        match other.remove_entry(&key(name, 12)) {
            Some((k, v)) => {
                let _ = writeln!(out, "took {} {} {v:?}", k.name, k.at);
            }
            None => out.push_str("none\n"),
        }
    }
    put(out, &mut table, "b", 1);
    put(out, &mut table, "a", 2);
    put(out, &mut table, "b", 3);
    match table.entry(key("a", 4)) {
        Entry::Vacant(_) => out.push_str("vacant\n"),
        Entry::Occupied(mut entry) => {
            let old = entry.insert(vec![40]);
            let _ = writeln!(out, "replaced {old:?}");
        }
    }
    table.entry(key("c", 5)).or_insert(vec![50]).push(51);
    table.entry(key("c", 6)).or_insert_with(|| {
        println!("never");
        vec![60]
    }).push(61);
    {
        let held = table.entry(key("d", 7)).or_insert_with(|| vec![70]);
        held.push(71);
        let n = held.len();
        let _ = writeln!(out, "held {n}");
    }
    match table.entry(key("b", 8)) {
        Entry::Vacant(_) => out.push_str("vacant\n"),
        Entry::Occupied(entry) => entry.into_mut().push(9),
    }
    match table.entry(key("a", 9)) {
        Entry::Vacant(_) => out.push_str("vacant\n"),
        Entry::Occupied(entry) => {
            let gone = entry.remove();
            let _ = writeln!(out, "removed {gone:?}");
        }
    }
    for (k, v) in table.listed() {
        let _ = writeln!(out, "{} {} {:?}", k.name, k.at, v);
    }
}

/// A map that is a field, asked through the struct that holds it: the key is made before the map is
/// asked, `or_insert` is given its value whether it needs it or not, `or_insert_with` only where
/// the key is new.
struct Doc {
    root: Map<String, u32>,
    seen: u32,
}

fn made(out: &mut String, what: &str, n: u32) -> u32 {
    let _ = writeln!(out, "made {what} {n}");
    n
}

fn named(out: &mut String, name: &str) -> String {
    let _ = writeln!(out, "key {name}");
    name.to_string()
}

impl Doc {
    fn add(&mut self, out: &mut String, name: &str, n: u32) {
        let at = self.root.entry(named(out, name)).or_insert(made(out, "eager", n));
        *at += 1;
        self.seen += 1;
    }

    fn lazy(&mut self, out: &mut String, name: &str, n: u32) {
        *self.root.entry(named(out, name)).or_insert_with(|| made(out, "lazy", n)) += 100;
    }

    fn tell(&mut self, out: &mut String, name: &str) {
        let found = self.root.entry(name).key().clone();
        let _ = writeln!(out, "asked {found}");
    }
}

fn doc(out: &mut String) {
    let mut doc = Doc { root: Map::new(), seen: 0 };
    doc.add(out, "x", 1);
    doc.add(out, "x", 2);
    doc.lazy(out, "x", 3);
    doc.lazy(out, "y", 4);
    doc.tell(out, "y");
    doc.tell(out, "z");
    for (k, v) in doc.root.listed() {
        let _ = writeln!(out, "{k} {v}");
    }
    let _ = writeln!(out, "seen {}", doc.seen);
}

pub fn run() -> String {
    let mut out = String::new();
    run_it(&mut out);
    doc(&mut out);
    out
}
