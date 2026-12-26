// A crate of this name: the translator has paths of its own for lists of slots, which must not be taken for these.
#[derive(Debug, Default)]
pub struct Slab {
    entries: Vec<Option<String>>,
}

pub fn len(slab: &Slab) -> usize {
    slab.entries.iter().filter(|e| e.is_some()).count()
}

pub fn item(slab: &Slab, key: usize) -> Option<&String> {
    slab.entries.get(key).and_then(|e| e.as_ref())
}

pub fn borrow(slab: &Slab) -> usize {
    slab.entries.len() * 10
}

pub mod at {
    pub fn next(key: usize) -> usize {
        key + 1
    }
}

impl Slab {
    pub fn insert(&mut self, text: &str) -> usize {
        let key = self.entries.len();
        self.entries.push(Some(text.to_string()));
        key
    }

    pub fn remove(&mut self, key: usize) -> Option<String> {
        if key < self.entries.len() { self.entries[key].take() } else { None }
    }
}

pub fn empty() -> Slab {
    Slab::default()
}
