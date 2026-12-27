// A map of the program keyed by `String`, as serde_json's over indexmap, beside a type that borrows as text
// and keys only a map of std, as a wire format's ShortString: text asks for the `String`.
use std::borrow::Borrow;
use std::collections::BTreeMap;

mod look {
    use std::borrow::Borrow;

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

    pub struct ListMap<K, V> {
        entries: Vec<(K, V)>,
    }

    impl<K: Eq, V> ListMap<K, V> {
        pub fn new() -> Self {
            ListMap { entries: Vec::new() }
        }

        pub fn insert(&mut self, key: K, value: V) -> Option<V> {
            for entry in self.entries.iter_mut() {
                if entry.0 == key {
                    return Some(std::mem::replace(&mut entry.1, value));
                }
            }
            self.entries.push((key, value));
            None
        }

        pub fn get<Q: ?Sized + Equivalent<K>>(&self, key: &Q) -> Option<&V> {
            for entry in &self.entries {
                if key.equivalent(&entry.0) {
                    return Some(&entry.1);
                }
            }
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Short(String);

impl Borrow<str> for Short {
    fn borrow(&self) -> &str {
        &self.0
    }
}

pub struct Table {
    fields: BTreeMap<Short, u32>,
}

pub struct Object {
    map: look::ListMap<String, u32>,
}

pub fn run() -> String {
    let mut table = Table { fields: BTreeMap::new() };
    table.fields.insert(Short("a".into()), 1);
    table.fields.insert(Short("b".into()), 2);
    let mut object = Object { map: look::ListMap::new() };
    let first = object.map.insert("a".to_string(), 3);
    let again = object.map.insert("a".to_string(), 4);
    let owned = String::from("a");
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        table.fields.iter().next_back(),
        first,
        again,
        object.map.get("a"),
        object.map.get(&owned),
        object.map.get("b")
    )
}
