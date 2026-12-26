//! A type with `PartialEq` of further right sides, which do other things than its own does: a bound
//! of `Eq` runs only its own.

use std::fmt::Write;

#[derive(Default, Clone, PartialEq, Eq)]
struct Id(String);

impl PartialEq<str> for Id {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<String> for Id {
    fn eq(&self, other: &String) -> bool {
        self.0.len() == other.len()
    }
}

struct Flat<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

impl<K: PartialEq + Eq, V> Flat<K, V> {
    fn put(&mut self, key: K, value: V) -> bool {
        for (at, k) in self.keys.iter().enumerate() {
            if *k == key {
                self.values[at] = value;
                return true;
            }
        }
        self.keys.push(key);
        self.values.push(value);
        false
    }
}

fn same<T: Eq>(a: &T, b: &T) -> bool {
    a == b
}

pub fn run() -> String {
    let mut map: Flat<Id, u32> = Flat { keys: Vec::new(), values: Vec::new() };
    let mut out = String::new();
    for (name, value) in [("a", 1), ("b", 2), ("a", 3)] {
        let was = map.put(Id(name.to_string()), value);
        writeln!(out, "{name} {was}").unwrap();
    }
    let first = Id("a".to_string());
    writeln!(out, "{} {}", map.values[0], map.keys.len()).unwrap();
    writeln!(out, "{} {}", same(&first, &map.keys[0]), same(&first, &map.keys[1])).unwrap();
    writeln!(out, "{} {}", first == *"a", first == "z".to_string()).unwrap();
    out
}
