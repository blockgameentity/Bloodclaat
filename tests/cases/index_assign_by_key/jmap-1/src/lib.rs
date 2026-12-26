//! A value and a map of the shape `serde_json` gives them: `v[k] = x` goes through `index_mut`, a
//! trait method chosen by the key's type, and an entry of a map of its own over `BTreeMap`'s.
use std::collections::{btree_map, BTreeMap};
use std::ops::{Index, IndexMut};

#[derive(Debug)]
pub enum Value {
    Null,
    Num(u32),
    Text(String),
    List(Vec<Value>),
    Object(Map),
}

#[derive(Debug)]
pub struct Map {
    map: BTreeMap<String, Value>,
}

pub enum Entry<'a> {
    Vacant(VacantEntry<'a>),
    Occupied(OccupiedEntry<'a>),
}

pub struct VacantEntry<'a> {
    vacant: btree_map::VacantEntry<'a, String, Value>,
}

pub struct OccupiedEntry<'a> {
    occupied: btree_map::OccupiedEntry<'a, String, Value>,
}

impl Map {
    pub fn new() -> Self {
        Map { map: BTreeMap::new() }
    }

    pub fn insert(&mut self, k: String, v: Value) -> Option<Value> {
        self.map.insert(k, v)
    }

    pub fn get(&self, k: &str) -> Option<&Value> {
        self.map.get(k)
    }

    pub fn entry<S>(&mut self, key: S) -> Entry<'_>
    where
        S: Into<String>,
    {
        match self.map.entry(key.into()) {
            btree_map::Entry::Vacant(vacant) => Entry::Vacant(VacantEntry { vacant }),
            btree_map::Entry::Occupied(occupied) => Entry::Occupied(OccupiedEntry { occupied }),
        }
    }
}

impl<'a> Entry<'a> {
    pub fn or_insert(self, default: Value) -> &'a mut Value {
        match self {
            Entry::Vacant(entry) => entry.insert(default),
            Entry::Occupied(entry) => entry.into_mut(),
        }
    }
}

impl<'a> VacantEntry<'a> {
    pub fn insert(self, value: Value) -> &'a mut Value {
        self.vacant.insert(value)
    }
}

impl<'a> OccupiedEntry<'a> {
    pub fn into_mut(self) -> &'a mut Value {
        self.occupied.into_mut()
    }
}

pub trait Key {
    fn read<'a>(&self, v: &'a Value) -> &'a Value;
    fn index_or_insert<'a>(&self, v: &'a mut Value) -> &'a mut Value;
}

impl Key for str {
    fn read<'a>(&self, v: &'a Value) -> &'a Value {
        match v {
            Value::Object(map) => map.get(self).expect("no such key"),
            _ => panic!("not an object"),
        }
    }

    fn index_or_insert<'a>(&self, v: &'a mut Value) -> &'a mut Value {
        if let Value::Null = v {
            *v = Value::Object(Map::new());
        }
        match v {
            Value::Object(map) => map.entry(self.to_owned()).or_insert(Value::Null),
            _ => panic!("cannot access key {:?}", self),
        }
    }
}

impl Key for usize {
    fn read<'a>(&self, v: &'a Value) -> &'a Value {
        match v {
            Value::List(list) => &list[*self],
            _ => panic!("not a list"),
        }
    }

    fn index_or_insert<'a>(&self, v: &'a mut Value) -> &'a mut Value {
        match v {
            Value::List(list) => {
                let len = list.len();
                list.get_mut(*self).unwrap_or_else(|| panic!("cannot access index {} of {}", self, len))
            }
            _ => panic!("cannot access index {}", self),
        }
    }
}

impl Key for String {
    fn read<'a>(&self, v: &'a Value) -> &'a Value {
        self[..].read(v)
    }

    fn index_or_insert<'a>(&self, v: &'a mut Value) -> &'a mut Value {
        self[..].index_or_insert(v)
    }
}

impl<T: ?Sized + Key> Key for &T {
    fn read<'a>(&self, v: &'a Value) -> &'a Value {
        (**self).read(v)
    }

    fn index_or_insert<'a>(&self, v: &'a mut Value) -> &'a mut Value {
        (**self).index_or_insert(v)
    }
}

impl<I: Key> Index<I> for Value {
    type Output = Value;

    fn index(&self, i: I) -> &Value {
        i.read(self)
    }
}

impl<I: Key> IndexMut<I> for Value {
    fn index_mut(&mut self, i: I) -> &mut Value {
        i.index_or_insert(self)
    }
}
