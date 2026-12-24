//! A stand-in for `hashbrown`: none of it is translated, and this is only what Rust runs. Its table is
//! a list of hashes and values, searched in order, calling `eq` on values of an equal hash.
pub mod table {
    pub struct HashTable<T> {
        items: Vec<(u64, T)>,
    }

    pub enum Entry<'a, T> {
        Occupied(OccupiedEntry<'a, T>),
        Vacant(VacantEntry<'a, T>),
    }

    pub struct OccupiedEntry<'a, T> {
        table: &'a mut HashTable<T>,
        at: usize,
    }

    pub struct VacantEntry<'a, T> {
        table: &'a mut HashTable<T>,
        hash: u64,
    }

    pub struct AbsentEntry;

    impl<T> OccupiedEntry<'_, T> {
        pub fn get(&self) -> &T {
            &self.table.items[self.at].1
        }

        pub fn get_mut(&mut self) -> &mut T {
            &mut self.table.items[self.at].1
        }

        pub fn remove(self) -> (T, ()) {
            (self.table.items.remove(self.at).1, ())
        }
    }

    impl<T> VacantEntry<'_, T> {
        pub fn insert(self, value: T) {
            self.table.items.push((self.hash, value));
        }
    }

    impl<T> HashTable<T> {
        pub fn new() -> Self {
            HashTable { items: Vec::new() }
        }

        pub fn len(&self) -> usize {
            self.items.len()
        }

        pub fn is_empty(&self) -> bool {
            self.items.is_empty()
        }

        fn position(&self, hash: u64, mut eq: impl FnMut(&T) -> bool) -> Option<usize> {
            self.items.iter().position(|(h, v)| *h == hash && eq(v))
        }

        pub fn find(&self, hash: u64, eq: impl FnMut(&T) -> bool) -> Option<&T> {
            let at = self.position(hash, eq)?;
            Some(&self.items[at].1)
        }

        pub fn find_mut(&mut self, hash: u64, eq: impl FnMut(&T) -> bool) -> Option<&mut T> {
            let at = self.position(hash, eq)?;
            Some(&mut self.items[at].1)
        }

        pub fn find_entry(&mut self, hash: u64, eq: impl FnMut(&T) -> bool) -> Result<OccupiedEntry<'_, T>, AbsentEntry> {
            match self.position(hash, eq) {
                Some(at) => Ok(OccupiedEntry { table: self, at }),
                None => Err(AbsentEntry),
            }
        }

        pub fn entry(&mut self, hash: u64, eq: impl FnMut(&T) -> bool, _hasher: impl Fn(&T) -> u64) -> Entry<'_, T> {
            match self.position(hash, eq) {
                Some(at) => Entry::Occupied(OccupiedEntry { table: self, at }),
                None => Entry::Vacant(VacantEntry { table: self, hash }),
            }
        }

        pub fn insert_unique(&mut self, hash: u64, value: T, _hasher: impl Fn(&T) -> u64) {
            self.items.push((hash, value));
        }

        pub fn retain(&mut self, mut keep: impl FnMut(&mut T) -> bool) {
            self.items.retain_mut(|(_, v)| keep(v));
        }

        pub fn clear(&mut self) {
            self.items.clear();
        }

        pub fn drain(&mut self) -> impl Iterator<Item = T> + '_ {
            self.items.drain(..).map(|(_, v)| v)
        }

        pub fn reserve(&mut self, more: usize, _hasher: impl Fn(&T) -> u64) {
            self.items.reserve(more);
        }

        pub fn iter(&self) -> impl Iterator<Item = &T> {
            self.items.iter().map(|(_, v)| v)
        }

        pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
            self.items.iter_mut().map(|(_, v)| v)
        }
    }
}

pub use table::HashTable;

pub mod hash_table {
    pub use crate::table::{AbsentEntry, Entry, HashTable, OccupiedEntry, VacantEntry};
}

pub mod map {
    pub struct HashMap<K, V> {
        inner: std::collections::HashMap<K, V>,
    }

    impl<K: std::hash::Hash + Eq, V> HashMap<K, V> {
        pub fn new() -> Self {
            HashMap { inner: std::collections::HashMap::new() }
        }

        pub fn insert(&mut self, k: K, v: V) -> Option<V> {
            self.inner.insert(k, v)
        }

        pub fn get(&self, k: &K) -> Option<&V> {
            self.inner.get(k)
        }

        pub fn len(&self) -> usize {
            self.inner.len()
        }
    }
}

pub mod set {
    pub struct HashSet<T> {
        inner: std::collections::HashSet<T>,
    }

    impl<T: std::hash::Hash + Eq> HashSet<T> {
        pub fn new() -> Self {
            HashSet { inner: std::collections::HashSet::new() }
        }

        pub fn insert(&mut self, v: T) -> bool {
            self.inner.insert(v)
        }

        pub fn contains(&self, v: &T) -> bool {
            self.inner.contains(v)
        }
    }
}

pub use map::HashMap;
pub use set::HashSet;
