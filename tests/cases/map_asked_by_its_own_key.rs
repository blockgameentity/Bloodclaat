//! A map asked through `Equivalent` by a key of the program's own type that borrows as nothing else, as h2 asks
//! indexmap's by a `StreamId`.
use std::borrow::Borrow;

pub trait Equivalent<K: ?Sized> {
    fn equivalent(&self, key: &K) -> bool;
}

impl<Q: ?Sized, K: ?Sized> Equivalent<K> for Q
where
    Q: Eq,
    K: Borrow<Q>,
{
    fn equivalent(&self, key: &K) -> bool {
        *self == *key.borrow()
    }
}

pub struct PairMap<K, V> {
    entries: Vec<(K, V)>,
}

impl<K, V> PairMap<K, V> {
    pub fn new() -> Self {
        PairMap { entries: Vec::new() }
    }
    pub fn insert(&mut self, key: K, value: V) {
        self.entries.push((key, value));
    }
    pub fn get<Q: ?Sized + Equivalent<K>>(&self, key: &Q) -> Option<&V> {
        self.entries.iter().find(|entry| key.equivalent(&entry.0)).map(|entry| &entry.1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamId(u32);

/// Equal whatever the case of its letters.
#[derive(Debug, Clone)]
pub struct Label {
    text: String,
}

impl PartialEq for Label {
    fn eq(&self, other: &Label) -> bool {
        self.text.eq_ignore_ascii_case(&other.text)
    }
}

impl Eq for Label {}

pub struct Store {
    ids: PairMap<StreamId, usize>,
    labels: PairMap<Label, StreamId>,
}

fn main() {
    let mut store = Store { ids: PairMap::new(), labels: PairMap::new() };
    store.ids.insert(StreamId(1), 10);
    store.ids.insert(StreamId(3), 30);
    store.labels.insert(Label { text: "First".to_string() }, StreamId(3));
    println!("{:?} {:?}", store.ids.get(&StreamId(3)), store.ids.get(&StreamId(2)));
    println!("{:?}", store.labels.get(&Label { text: "FIRST".to_string() }));
}
