//! A map that keeps the order of its entries, as `indexmap` does: a table of positions beside a list.
//! Only a few hashes, so that many names share one.
use hashbrown::hash_table::{Entry, HashTable};
use hashbrown::{HashMap, HashSet};

fn same(entries: &[(u32, u32)], key: u32) -> impl Fn(&usize) -> bool + '_ {
    move |&i| entries[i].0 == key
}

fn hashes(entries: &[(u32, u32)]) -> impl Fn(&usize) -> u64 + '_ {
    move |&i| hash(entries[i].0)
}

fn maps() {
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for n in 0..30 {
        map.insert(n % 11, n);
        seen.insert(n % 7);
    }
    println!("{} {:?} {:?} {}", map.len(), map.get(&3), map.get(&99), seen.contains(&6));
}

/// Writes through an entry, and takes every value out.
fn counts() {
    let mut table: HashTable<u64> = HashTable::new();
    for n in 0..50 {
        let key = n % 13;
        let h = key % 3;
        match table.entry(h, |&v| v % 100 == key, |&v| v % 100 % 3) {
            Entry::Occupied(mut found) => *found.get_mut() += 100,
            Entry::Vacant(free) => {
                free.insert(key);
            }
        }
    }
    let mut all: Vec<u64> = table.drain().collect();
    all.sort();
    println!("{:?} {}", all, table.len());
}

struct Ordered {
    entries: Vec<(u32, u32)>,
    indices: HashTable<usize>,
    asked: u32,
}

fn hash(key: u32) -> u64 {
    u64::from(key % 5)
}

impl Ordered {
    fn new() -> Self {
        Ordered { entries: Vec::new(), indices: HashTable::new(), asked: 0 }
    }

    fn insert(&mut self, key: u32, value: u32) -> Option<u32> {
        let entries = &self.entries;
        match self.indices.entry(hash(key), |&i| entries[i].0 == key, |&i| hash(entries[i].0)) {
            Entry::Occupied(found) => {
                let i = *found.get();
                let old = self.entries[i].1;
                self.entries[i].1 = value;
                Some(old)
            }
            Entry::Vacant(free) => {
                free.insert(self.entries.len());
                self.entries.push((key, value));
                None
            }
        }
    }

    fn index_of(&mut self, key: u32) -> Option<usize> {
        let mut asked = 0;
        let entries = &self.entries;
        let found = self.indices.find(hash(key), |&i| {
            asked += 1;
            entries[i].0 == key
        });
        let found = found.copied();
        // Only entries of the key's hash are compared.
        self.asked += if asked > 0 { 1 } else { 0 };
        found
    }

    fn swap_remove(&mut self, key: u32) -> Option<u32> {
        let i = match self.indices.find_entry(hash(key), same(&self.entries, key)) {
            Ok(found) => found.remove().0,
            Err(_) => return None,
        };
        let (_, value) = self.entries.swap_remove(i);
        if i < self.entries.len() {
            let moved = self.entries[i].0;
            let old = self.entries.len();
            let at = self.indices.find_mut(hash(moved), |&j| j == old).expect("the moved index");
            *at = i;
        }
        Some(value)
    }

    fn drop_odd(&mut self) {
        let entries = &self.entries;
        self.indices.retain(|i| entries[*i].1 % 2 == 0);
        let mut kept = Vec::new();
        for &(k, v) in &self.entries {
            if v % 2 == 0 {
                kept.push((k, v));
            }
        }
        self.entries = kept;
        self.indices.clear();
        for i in 0..self.entries.len() {
            let entries = &self.entries;
            self.indices.insert_unique(hash(entries[i].0), i, hashes(entries));
        }
    }
}

fn main() {
    maps();
    counts();
    let mut m = Ordered::new();
    for n in 0..40 {
        m.insert(n * 7 % 41, n);
    }
    println!("{:?} {:?}", m.insert(7, 100), m.insert(1000, 1));
    for key in [0, 7, 14, 1000, 9999] {
        println!("{:?}", m.index_of(key));
    }
    println!("{:?} {:?}", m.swap_remove(14), m.swap_remove(14));
    for n in 0..20 {
        m.swap_remove(n * 2);
    }
    let mut positions: Vec<usize> = m.indices.iter().copied().collect();
    positions.sort();
    println!("{} {} {:?}", m.indices.len(), m.entries.len(), positions);
    for i in m.indices.iter_mut() {
        *i += 0;
    }
    for &(k, v) in &m.entries.clone() {
        let at = m.index_of(k).unwrap();
        assert!(m.entries[at] == (k, v));
    }
    m.drop_odd();
    let mut total = 0;
    for &i in m.indices.iter() {
        total += m.entries[i].1;
    }
    println!("{} {} {}", m.indices.len(), total, m.asked);
}
