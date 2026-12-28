//@ gap: a `&mut self` method, Steps::next, on a dyn that answers a value holding a lent slice
//! A map of one of several key types walked through a boxed trait object that hands out values with a lent slice, as
//! protobuf's `DynamicMap::reflect_iter`.
use std::collections::{hash_map, HashMap};
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq)]
struct Kind {
    names: Vec<String>,
}

#[derive(Debug, Clone)]
enum Held {
    Number(u32),
    Bytes(Vec<u8>),
}

#[derive(Debug)]
enum Shown<'a> {
    Number(u32),
    Bytes(&'a [u8]),
}

impl Held {
    fn shown(&self) -> Shown<'_> {
        match self {
            Held::Number(n) => Shown::Number(*n),
            Held::Bytes(b) => Shown::Bytes(b),
        }
    }
}

trait Key: Eq + Hash {
    fn key(&self) -> Shown<'_>;
}

impl Key for u32 {
    fn key(&self) -> Shown<'_> {
        Shown::Number(*self)
    }
}

impl Key for Vec<u8> {
    fn key(&self) -> Shown<'_> {
        Shown::Bytes(self)
    }
}

trait Steps<'a> {
    fn next(&mut self) -> Option<(Shown<'a>, Shown<'a>)>;
    fn kind(&self) -> Kind;
}

struct Walk<'a> {
    imp: Box<dyn Steps<'a> + 'a>,
}

impl<'a> Walk<'a> {
    fn new<I: Steps<'a> + 'a>(imp: I) -> Walk<'a> {
        Walk { imp: Box::new(imp) }
    }
}

struct Pairs<'a, K: Key + 'static> {
    iter: hash_map::Iter<'a, K, Held>,
    kind: &'a Kind,
}

impl<'a, K: Key + 'static> Steps<'a> for Pairs<'a, K> {
    fn next(&mut self) -> Option<(Shown<'a>, Shown<'a>)> {
        self.iter.next().map(|(k, v)| (k.key(), v.shown()))
    }

    fn kind(&self) -> Kind {
        self.kind.clone()
    }
}

trait Reflect {
    fn walk(&self) -> Walk<'_>;
}

enum Maps {
    Numbers(HashMap<u32, Held>),
    Bytes(HashMap<Vec<u8>, Held>),
}

struct Dynamic {
    kind: Kind,
    maps: Maps,
}

impl Reflect for Dynamic {
    fn walk(&self) -> Walk<'_> {
        match &self.maps {
            Maps::Numbers(m) => Walk::new(Pairs { iter: m.iter(), kind: &self.kind }),
            Maps::Bytes(m) => Walk::new(Pairs { iter: m.iter(), kind: &self.kind }),
        }
    }
}

fn main() {
    let kind = Kind { names: vec!["held".to_string()] };
    let numbers = Dynamic { kind: kind.clone(), maps: Maps::Numbers(HashMap::from([(7, Held::Bytes(vec![1, 2]))])) };
    let bytes = Dynamic { kind, maps: Maps::Bytes(HashMap::from([(vec![9], Held::Number(3))])) };
    for d in [&numbers, &bytes] {
        let mut walk = d.walk();
        println!("{:?}", walk.imp.kind().names);
        while let Some((k, v)) = walk.imp.next() {
            println!("{k:?} {v:?}");
        }
    }
}
