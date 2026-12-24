//! A method that looks a `BTreeMap<String, _>` up by whatever `String` borrows as, as toml's
//! `Map::get`: that is text, so callers hand over `&str` or `&String` alike.

use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::hash::Hash;

struct Table {
    map: BTreeMap<String, u32>,
}

impl Table {
    fn get<Q>(&self, key: &Q) -> Option<&u32>
    where
        String: Borrow<Q>,
        Q: ?Sized + Ord + Eq + Hash,
    {
        self.map.get(key)
    }

    fn has<Q>(&self, key: &Q) -> bool
    where
        String: Borrow<Q>,
        Q: ?Sized + Ord + Eq + Hash,
    {
        self.map.contains_key(key)
    }

    fn take<Q>(&mut self, key: &Q) -> Option<u32>
    where
        String: Borrow<Q>,
        Q: ?Sized + Ord + Eq + Hash,
    {
        self.map.remove(key)
    }
}

fn main() {
    let mut table = Table { map: BTreeMap::new() };
    table.map.insert("one".to_string(), 1);
    table.map.insert("two".to_string(), 2);
    let owned = "two".to_string();
    for value in [table.get("one"), table.get(&owned), table.get("six")] {
        match value {
            Some(v) => println!("{v}"),
            None => println!("none"),
        }
    }
    println!("{} {}", table.has("one"), table.has("six"));
    println!("{}", table.take("one").unwrap_or(0));
    println!("{} {}", table.has("one"), table.map.len());
}
