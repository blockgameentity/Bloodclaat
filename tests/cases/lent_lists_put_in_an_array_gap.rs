//@ gap: Last.made: an array of borrowed lists that is made, changed or read other than by its elements
//@ gap: Last.put_some: an array of borrowed lists that is made, changed or read other than by its elements
//@ gap: Last.empty: an array of borrowed lists that is made, changed or read other than by its elements
//@ gap: Last.count: an array of borrowed lists that is made, changed or read other than by its elements
//@ gap: Last.parts: an array of borrowed lists that is made, changed or read other than by its elements
//! An array of borrowed lists that a method puts one into, made by a closure, emptied through a `&mut` or taken whole: each a gap
//! of its own, and what else the struct has is translated.
pub struct Last<'t> {
    last: [Option<&'t [u8]>; 3],
}

impl<'t> Last<'t> {
    pub fn new() -> Self {
        Last { last: [None; 3] }
    }

    pub fn made() -> Self {
        Last { last: std::array::from_fn(|_| None) }
    }

    pub fn put(&mut self, at: usize, name: &'t [u8]) {
        self.last[at] = Some(name);
    }

    pub fn put_some(&mut self, at: usize, name: Option<&'t [u8]>) {
        self.last[at] = name;
    }

    pub fn empty(&mut self, at: usize) -> usize {
        self.last[at].take().map_or(0, |n| n.len())
    }

    pub fn count(&self) -> usize {
        self.last.iter().flatten().count()
    }

    pub fn parts(self) -> usize {
        let Last { last } = self;
        last.len()
    }

    pub fn len(&self, at: usize) -> usize {
        self.last[at].map_or(0, |n| n.len())
    }
}

/// Owns its lists as written, beside something borrowed: no gap.
pub struct Own<'t> {
    pub name: &'t str,
    pub last: [Option<Vec<u8>>; 2],
}

impl Own<'_> {
    pub fn count(&self) -> usize {
        self.last.iter().flatten().count() + self.name.len()
    }
}

pub fn run() -> usize {
    let text = b"abc".to_vec();
    let mut l = Last::new();
    l.put(1, &text);
    let own = Own { name: "ab", last: [None, Some(vec![1])] };
    l.len(0) + l.len(1) + own.count()
}
