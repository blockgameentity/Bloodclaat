//! A type copied for each type it is given, for a `Vec`: a field says `Vec<u8>` and a body also names its allocator, as
//! the cache of rustls' ServerSessionMemoryCache behind its own `Mutex<T>`.
use std::collections::HashMap;
use std::sync::{Arc, Mutex as StdMutex};

pub struct Mutex<T> {
    inner: StdMutex<T>,
}

impl<T> Mutex<T> {
    pub fn new(data: T) -> Self {
        Self { inner: StdMutex::new(data) }
    }
    pub fn change<R>(&self, f: impl Fn(&mut T) -> R) -> R {
        let mut held = self.inner.lock().unwrap();
        f(&mut held)
    }
}

pub struct Limited<K, V> {
    map: HashMap<K, V>,
    most: usize,
}

impl<K: Eq + std::hash::Hash, V> Limited<K, V> {
    pub fn new(most: usize) -> Self {
        Self { map: HashMap::new(), most }
    }
    pub fn insert(&mut self, k: K, v: V) -> bool {
        self.map.len() < self.most && self.map.insert(k, v).is_none()
    }
}

pub struct Memory {
    cache: Mutex<Limited<Vec<u8>, Vec<u8>>>,
}

impl Memory {
    pub fn new(size: usize) -> Arc<Self> {
        Arc::new(Self { cache: Mutex::new(Limited::new(size)) })
    }
    pub fn put(&self, k: Vec<u8>, v: Vec<u8>) -> bool {
        self.cache.change(|c| c.insert(k.clone(), v.clone()))
    }
    pub fn get(&self, k: &[u8]) -> Option<Vec<u8>> {
        self.cache.change(|c| c.map.get(k).cloned())
    }
}

pub fn run() -> String {
    let m = Memory::new(2);
    let first = m.put(vec![1], vec![2, 3]);
    let again = m.put(vec![1], vec![4]);
    let more = m.put(vec![9], vec![]);
    let full = m.put(vec![7], vec![7]);
    format!("{first} {again} {more} {full} {:?} {:?}", m.get(&[1]), m.get(&[7]))
}
