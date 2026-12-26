//! A list of references to text, collected from an iterator of the program's own that lends them.
struct Keys<'a> {
    inner: std::slice::Iter<'a, (String, u32)>,
}

impl<'a> Iterator for Keys<'a> {
    type Item = &'a String;
    fn next(&mut self) -> Option<&'a String> {
        self.inner.next().map(|pair| &pair.0)
    }
}

struct Map {
    pairs: Vec<(String, u32)>,
}

impl Map {
    fn keys(&self) -> Keys<'_> {
        Keys { inner: self.pairs.iter() }
    }
    fn at(&self, key: &str) -> Option<u32> {
        self.pairs.iter().find(|p| p.0 == key).map(|p| p.1)
    }
}

fn write(map: &Map) -> String {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_unstable();
    let mut out = String::new();
    for (index, key) in keys.into_iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        out.push_str(key);
        out.push_str(&map.at(key).unwrap_or(0).to_string());
    }
    out
}

fn main() {
    let map = Map { pairs: vec![("b".into(), 1), ("a".into(), 2)] };
    println!("{} {}", write(&map), map.pairs.len());
}
