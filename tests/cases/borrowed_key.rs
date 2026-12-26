//! A map looked up by what its keys borrow as, as indexmap does through `equivalent`: the key's
//! `Borrow`, not its fields, decides which key is found. `Key`'s decor counts for nothing.

use std::borrow::Borrow;
use std::hash::{BuildHasher, Hash, Hasher, RandomState};

mod look {
    use std::borrow::Borrow;
    use std::hash::{BuildHasher, Hash, RandomState};

    pub trait Equivalent<K: ?Sized> {
        fn equivalent(&self, key: &K) -> bool;
    }

    impl<Q: ?Sized, K: ?Sized> Equivalent<K> for Q
    where
        Q: Eq,
        K: Borrow<Q>,
    {
        fn equivalent(&self, key: &K) -> bool {
            PartialEq::eq(self, key.borrow())
        }
    }

    pub struct IndexMap<K, V> {
        entries: Vec<(u64, K, V)>,
        state: RandomState,
    }

    impl<K: Hash + Eq, V> IndexMap<K, V> {
        pub fn new() -> Self {
            IndexMap { entries: Vec::new(), state: RandomState::new() }
        }

        pub fn insert(&mut self, key: K, value: V) {
            let hash = self.state.hash_one(&key);
            self.entries.push((hash, key, value));
        }

        pub fn get<Q: ?Sized + Hash + Equivalent<K>>(&self, key: &Q) -> Option<&V> {
            let hash = self.state.hash_one(key);
            for entry in &self.entries {
                if entry.0 == hash && key.equivalent(&entry.1) {
                    return Some(&entry.2);
                }
            }
            None
        }

        pub fn len(&self) -> usize {
            self.entries.len()
        }
    }
}

// Borrows as text and is never compared, as lapin's `Queue`: it can key no map.
struct Queue {
    name: String,
}

impl Borrow<str> for Queue {
    fn borrow(&self) -> &str {
        &self.name
    }
}

// Borrows as text too, declared first, and keys no map.
struct Label {
    text: String,
}

impl Borrow<str> for Label {
    fn borrow(&self) -> &str {
        &self.text
    }
}

impl PartialEq for Label {
    fn eq(&self, other: &Label) -> bool {
        self.text == other.text
    }
}

impl Eq for Label {}

struct Key {
    name: String,
    decor: u32,
}

impl Borrow<str> for Key {
    fn borrow(&self) -> &str {
        &self.name
    }
}

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.as_str().hash(state);
    }
}

impl PartialEq for Key {
    fn eq(&self, other: &Key) -> bool {
        self.name == other.name
    }
}

impl Eq for Key {}

// As `toml_edit`'s tables hold theirs.
struct Table {
    items: look::IndexMap<Key, String>,
}

fn key(name: &str, decor: u32) -> Key {
    Key { name: name.to_string(), decor }
}

fn main() {
    let mut table = Table { items: look::IndexMap::new() };
    let map = &mut table.items;
    map.insert(key("alpha", 1), "first".to_string());
    map.insert(key("beta", 2), "second".to_string());
    for name in ["beta", "alpha", "gamma"] {
        match map.get(name) {
            Some(value) => println!("{name}: {value}"),
            None => println!("{name}: none"),
        }
    }
    let asked = key("beta", 9);
    match map.get(&asked) {
        Some(value) => println!("decor {}: {value}", asked.decor),
        None => println!("not found by key"),
    }
    let mut numbers: look::IndexMap<u32, u32> = look::IndexMap::new();
    numbers.insert(4, 40);
    numbers.insert(5, 50);
    for number in [5, 6] {
        match numbers.get(&number) {
            Some(value) => println!("{number}: {value}"),
            None => println!("{number}: none"),
        }
    }
    println!("{} and {}", numbers.len(), map.len());
    let label = Label { text: "label".to_string() };
    let other: &str = label.borrow();
    println!("{other} {}", label == label);
    let queue = Queue { name: "queue".to_string() };
    let other: &str = queue.borrow();
    println!("{other}");
}
