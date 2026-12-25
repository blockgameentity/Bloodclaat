//! A list map looked up by what its key borrows as, as clap's `FlatMap`.
use std::borrow::Borrow;

#[derive(Debug, PartialEq, Eq, Clone)]
struct Id(String);

impl AsRef<str> for Id {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for Id {
    fn borrow(&self) -> &str {
        &self.0
    }
}

struct Map<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

impl<K: PartialEq + Eq, V> Map<K, V> {
    fn contains_key<Q: ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Eq,
    {
        for existing in &self.keys {
            if existing.borrow() == key {
                return true;
            }
        }
        false
    }

    fn get<Q: ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Eq,
    {
        for (index, existing) in self.keys.iter().enumerate() {
            if existing.borrow() == key {
                return Some(&self.values[index]);
            }
        }
        None
    }
}

pub fn run() -> String {
    let map = Map { keys: vec![Id("a".to_string()), Id("b".to_string())], values: vec![1u32, 2] };
    let same = Id("b".to_string());
    let words: Map<String, u32> = Map { keys: vec!["w".to_string()], values: vec![7] };
    format!(
        "{} {} {} {:?} {:?} {:?} {} {:?}",
        map.contains_key("a"),
        map.contains_key("c"),
        map.contains_key(&same),
        map.get("b"),
        map.get(&same),
        map.get("z"),
        words.contains_key("w"),
        words.get("w"),
    )
}
