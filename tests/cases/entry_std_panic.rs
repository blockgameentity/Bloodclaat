//! A panic while an element of an entry's map is worked on ends the program with what was printed.
use std::collections::{btree_map, BTreeMap};

struct Map {
    map: BTreeMap<String, Vec<u32>>,
}

enum Entry<'a> {
    Vacant(VacantEntry<'a>),
    Occupied(OccupiedEntry<'a>),
}

struct VacantEntry<'a> {
    vacant: btree_map::VacantEntry<'a, String, Vec<u32>>,
}

struct OccupiedEntry<'a> {
    occupied: btree_map::OccupiedEntry<'a, String, Vec<u32>>,
}

impl Map {
    fn entry(&mut self, key: &str) -> Entry<'_> {
        match self.map.entry(key.to_string()) {
            btree_map::Entry::Vacant(vacant) => Entry::Vacant(VacantEntry { vacant }),
            btree_map::Entry::Occupied(occupied) => Entry::Occupied(OccupiedEntry { occupied }),
        }
    }
}

impl<'a> Entry<'a> {
    fn or_insert(self, default: Vec<u32>) -> &'a mut Vec<u32> {
        match self {
            Entry::Vacant(entry) => entry.vacant.insert(default),
            Entry::Occupied(entry) => entry.occupied.into_mut(),
        }
    }
}

fn main() {
    let mut table = Map { map: BTreeMap::new() };
    table.entry("a").or_insert(vec![1]).push(2);
    println!("before {}", table.map.len());
    let held = table.entry("a").or_insert(vec![]);
    held.push(3);
    println!("held {} {}", held.len(), held[7]);
    println!("after");
}
