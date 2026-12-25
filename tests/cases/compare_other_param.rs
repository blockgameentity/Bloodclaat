//! A key compared with whatever it is asked with, `KeyType: PartialEq<K>`, as clap's `MKeyMap`.

#[derive(Clone)]
enum Key {
    Long(String),
    Short(char),
}

impl PartialEq<str> for Key {
    fn eq(&self, rhs: &str) -> bool {
        match self {
            Key::Long(l) => l == rhs,
            _ => false,
        }
    }
}

impl PartialEq<char> for Key {
    fn eq(&self, rhs: &char) -> bool {
        match self {
            Key::Short(c) => c == rhs,
            _ => false,
        }
    }
}

struct Keys(Vec<Key>);

impl Keys {
    fn contains<K>(&self, key: K) -> bool
    where
        Key: PartialEq<K>,
    {
        self.0.iter().any(|x| *x == key)
    }

    fn get<K: ?Sized>(&self, key: &K) -> Option<usize>
    where
        Key: PartialEq<K>,
    {
        for (i, k) in self.0.iter().enumerate() {
            if k == key {
                return Some(i);
            }
        }
        None
    }
}

pub fn run() -> String {
    let keys = Keys(vec![Key::Long("all".to_string()), Key::Short('a')]);
    format!("{} {} {:?} {:?}", keys.contains('a'), keys.contains('b'), keys.get("all"), keys.get(&'a'))
}
