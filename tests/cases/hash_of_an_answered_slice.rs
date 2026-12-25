// A hand-written `hash` that feeds the hasher a slice a method answers, as rustix's SocketAddrAny.
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

struct Addr {
    storage: Vec<u8>,
    len: usize,
}

impl Addr {
    fn bytes(&self) -> &[u8] {
        &self.storage[..self.len]
    }
}

impl PartialEq for Addr {
    fn eq(&self, other: &Addr) -> bool {
        self.bytes() == other.bytes()
    }
}

impl Eq for Addr {}

impl Hash for Addr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.bytes().hash(state)
    }
}

struct Named<'a>(&'a [u8]);

impl Hash for Named<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let kept = self.0;
        kept.hash(state)
    }
}

impl PartialEq for Named<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for Named<'_> {}

fn main() {
    let mut names = HashSet::new();
    for name in [&b"ab"[..], &b"cd"[..], &b"ab"[..]] {
        names.insert(Named(name));
    }
    println!("{}", names.len());
    let mut seen = HashSet::new();
    for len in [2usize, 3, 2, 4, 3] {
        seen.insert(Addr { storage: vec![1, 2, 3, 4, 5], len });
    }
    println!("{}", seen.len());
    println!("{}", seen.contains(&Addr { storage: vec![1, 2, 9], len: 2 }));
}
