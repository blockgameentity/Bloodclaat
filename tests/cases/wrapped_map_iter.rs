use std::collections::BTreeMap;

struct Entries<'a> {
    iter: std::collections::btree_map::Iter<'a, String, String>,
}

impl<'a> Iterator for Entries<'a> {
    type Item = (&'a String, &'a String);

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}

struct Held<'a> {
    iter: std::collections::btree_map::Values<'a, String, String>,
}

impl<'a> Iterator for Held<'a> {
    type Item = &'a String;

    fn next(&mut self) -> Option<&'a String> {
        self.iter.next()
    }
}

fn main() {
    let mut map = BTreeMap::new();
    map.insert("b".to_string(), "two".to_string());
    map.insert("a".to_string(), "one".to_string());
    let mut entries = Entries { iter: map.iter() };
    while let Some((k, v)) = entries.next() {
        println!("{k}={v}");
    }
    let mut held = Held { iter: map.values() };
    while let Some(v) = held.next() {
        println!("{}", v.len());
    }
}
