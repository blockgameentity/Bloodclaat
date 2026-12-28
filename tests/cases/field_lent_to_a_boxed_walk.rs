//! A field of `self` lent to a value behind a `Box<dyn>` that a trait method answers, as the value type in protobuf's
//! `DynamicMap::reflect_iter`.
use std::collections::{hash_map, HashMap};
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq)]
struct Kind {
    names: Vec<String>,
}

trait Steps<'a> {
    fn next(&mut self) -> Option<u32>;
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

struct Pairs<'a, K: Eq + Hash + 'static> {
    iter: hash_map::Iter<'a, K, u32>,
    kind: &'a Kind,
}

impl<'a, K: Eq + Hash + 'static> Steps<'a> for Pairs<'a, K> {
    fn next(&mut self) -> Option<u32> {
        self.iter.next().map(|(_, v)| *v)
    }

    fn kind(&self) -> Kind {
        self.kind.clone()
    }
}

trait Reflect {
    fn walk(&self) -> Walk<'_>;
}

enum Maps {
    Numbers(HashMap<u32, u32>),
    Texts(HashMap<String, u32>),
}

struct Dynamic {
    kind: Kind,
    maps: Maps,
}

impl Reflect for Dynamic {
    fn walk(&self) -> Walk<'_> {
        match &self.maps {
            Maps::Numbers(m) => Walk::new(Pairs { iter: m.iter(), kind: &self.kind }),
            Maps::Texts(m) => Walk::new(Pairs { iter: m.iter(), kind: &self.kind }),
        }
    }
}

fn main() {
    let kind = Kind { names: vec!["held".to_string()] };
    let numbers = Dynamic { kind: kind.clone(), maps: Maps::Numbers(HashMap::from([(7, 1)])) };
    let texts = Dynamic { kind, maps: Maps::Texts(HashMap::from([("nine".to_string(), 3)])) };
    for d in [&numbers, &texts] {
        let mut walk = d.walk();
        println!("{:?}", walk.imp.kind().names);
        while let Some(v) = walk.imp.next() {
            println!("{v}");
        }
    }
    println!("{:?} {:?}", numbers.kind, texts.kind);
}
