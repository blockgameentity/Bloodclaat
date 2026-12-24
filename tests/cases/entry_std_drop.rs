//! A value of an entry's map is dropped once, when the map lets go of it: an entry held in the
//! program's own type takes nothing with it.
use std::collections::{btree_map, BTreeMap};

struct Noisy {
    name: String,
    count: u32,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {} {}", self.name, self.count);
    }
}

struct Map {
    map: BTreeMap<String, Noisy>,
}

enum Entry<'a> {
    Vacant(VacantEntry<'a>),
    Occupied(OccupiedEntry<'a>),
}

struct VacantEntry<'a> {
    vacant: btree_map::VacantEntry<'a, String, Noisy>,
}

struct OccupiedEntry<'a> {
    occupied: btree_map::OccupiedEntry<'a, String, Noisy>,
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
    fn or_insert_with<F: FnOnce() -> Noisy>(self, default: F) -> &'a mut Noisy {
        match self {
            Entry::Vacant(entry) => entry.insert(default()),
            Entry::Occupied(entry) => entry.into_mut(),
        }
    }
}

impl<'a> VacantEntry<'a> {
    fn insert(self, value: Noisy) -> &'a mut Noisy {
        self.vacant.insert(value)
    }
}

impl<'a> OccupiedEntry<'a> {
    fn into_mut(self) -> &'a mut Noisy {
        self.occupied.into_mut()
    }

    fn insert(&mut self, value: Noisy) -> Noisy {
        self.occupied.insert(value)
    }

    fn remove(self) -> Noisy {
        self.occupied.remove()
    }
}

fn noisy(name: &str) -> Noisy {
    println!("made {name}");
    Noisy { name: name.to_string(), count: 0 }
}

fn main() {
    let mut table = Map { map: BTreeMap::new() };
    table.entry("a").or_insert_with(|| noisy("first")).count += 1;
    table.entry("a").or_insert_with(|| noisy("unused")).count += 1;
    match table.entry("b") {
        Entry::Vacant(entry) => {
            entry.insert(noisy("second"));
        }
        Entry::Occupied(_) => println!("occupied"),
    }
    match table.entry("a") {
        Entry::Vacant(_) => println!("vacant"),
        Entry::Occupied(mut entry) => {
            let old = entry.insert(noisy("third"));
            println!("had {}", old.count);
        }
    }
    match table.entry("b") {
        Entry::Vacant(_) => println!("vacant"),
        Entry::Occupied(entry) => {
            let gone = entry.remove();
            println!("removed {}", gone.name);
        }
    }
    println!("left {}", table.map.len());
}
