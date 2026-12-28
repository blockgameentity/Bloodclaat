// A value of a type parameter lent out of a variant that a list holds, by `get` and by an index,
// as in a slab; and one shown by a hand-written Debug from an Option of a struct.
use std::fmt;
use std::ops;

#[derive(Clone)]
enum Entry<T> {
    Vacant(usize),
    Occupied(T),
}

struct Slab<T> {
    entries: Vec<Entry<T>>,
}

impl<T> Slab<T> {
    fn get(&self, key: usize) -> Option<&T> {
        match self.entries.get(key) {
            Some(Entry::Occupied(val)) => Some(val),
            _ => None,
        }
    }
}

impl<T> ops::Index<usize> for Slab<T> {
    type Output = T;
    fn index(&self, key: usize) -> &T {
        match self.entries.get(key) {
            Some(Entry::Occupied(v)) => v,
            _ => panic!("invalid key"),
        }
    }
}

struct Held<S, F> {
    state: S,
    #[allow(dead_code)]
    f: F,
}

struct Scan<S, F> {
    held: Option<Held<S, F>>,
}

impl<S: fmt::Debug, F> fmt::Debug for Scan<S, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scan")
            .field("state", &self.held.as_ref().map(|s| &s.state))
            .field("done", &self.held.is_none())
            .finish()
    }
}

fn main() {
    let s = Slab { entries: vec![Entry::Occupied("a".to_string()), Entry::Vacant(7), Entry::Occupied("b".to_string())] };
    println!("{:?} {:?} {:?} {}", s.get(0), s.get(1), s.get(5), s[2]);
    if let Some(Entry::Vacant(n)) = s.entries.get(1) {
        println!("{n}");
    }
    let n = Slab { entries: vec![Entry::Occupied(4u8)] };
    println!("{}", n[0]);
    let scan = Scan { held: Some(Held { state: vec![1, 2], f: 3u8 }) };
    println!("{scan:?}");
    let done: Scan<u8, u8> = Scan { held: None };
    println!("{done:?}");
}
