//! A stand-in for `dashmap`, none of which is translated: the methods and guards the case uses.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard};

pub struct DashMap<K, V> {
    all: Mutex<HashMap<K, V>>,
}

impl<K: Eq + Hash + Clone, V: Clone> Clone for DashMap<K, V> {
    fn clone(&self) -> Self {
        DashMap { all: Mutex::new(self.all.lock().unwrap().clone()) }
    }
}

impl<K: Eq + Hash + Clone, V> Default for DashMap<K, V> {
    fn default() -> Self {
        DashMap { all: Mutex::new(HashMap::new()) }
    }
}

impl<K: Eq + Hash + Clone, V> DashMap<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.all.lock().unwrap().contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.all.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_mut<'a>(&'a self, key: &K) -> Option<mapref::one::RefMut<'a, K, V>> {
        let held = self.all.lock().unwrap();
        if !held.contains_key(key) {
            return None;
        }
        Some(mapref::one::RefMut::new(held, key.clone()))
    }

    pub fn entry<'a>(&'a self, key: K) -> mapref::entry::Entry<'a, K, V> {
        mapref::entry::Entry::new(self.all.lock().unwrap(), key)
    }
}

pub mod mapref {
    pub mod one {
        use std::collections::HashMap;
        use std::hash::Hash;
        use std::ops::{Deref, DerefMut};
        use std::sync::MutexGuard;

        pub struct RefMut<'a, K, V> {
            held: MutexGuard<'a, HashMap<K, V>>,
            key: K,
        }

        impl<'a, K: Eq + Hash, V> RefMut<'a, K, V> {
            pub(crate) fn new(held: MutexGuard<'a, HashMap<K, V>>, key: K) -> Self {
                RefMut { held, key }
            }
        }

        impl<K: Eq + Hash, V> Deref for RefMut<'_, K, V> {
            type Target = V;
            fn deref(&self) -> &V {
                &self.held[&self.key]
            }
        }

        impl<K: Eq + Hash, V> DerefMut for RefMut<'_, K, V> {
            fn deref_mut(&mut self) -> &mut V {
                self.held.get_mut(&self.key).unwrap()
            }
        }
    }

    pub mod entry {
        use super::one::RefMut;
        use std::collections::HashMap;
        use std::hash::Hash;
        use std::sync::MutexGuard;

        pub struct Entry<'a, K, V> {
            held: MutexGuard<'a, HashMap<K, V>>,
            key: K,
        }

        impl<'a, K: Eq + Hash + Clone, V> Entry<'a, K, V> {
            pub(crate) fn new(held: MutexGuard<'a, HashMap<K, V>>, key: K) -> Self {
                Entry { held, key }
            }

            pub fn or_insert(mut self, value: V) -> RefMut<'a, K, V> {
                self.held.entry(self.key.clone()).or_insert(value);
                RefMut::new(self.held, self.key)
            }
        }
    }
}
