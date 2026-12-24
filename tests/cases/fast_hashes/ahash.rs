//! A stand-in for `ahash`: its maps and sets wrap those of `std`.
pub mod hash_map {
    use std::collections::HashMap;
    use std::ops::{Deref, DerefMut};

    pub struct AHashMap<K, V>(HashMap<K, V>);

    impl<K, V> AHashMap<K, V> {
        pub fn new() -> Self {
            AHashMap(HashMap::new())
        }

        pub fn with_capacity(capacity: usize) -> Self {
            AHashMap(HashMap::with_capacity(capacity))
        }
    }

    impl<K, V> Default for AHashMap<K, V> {
        fn default() -> Self {
            AHashMap(HashMap::new())
        }
    }

    impl<K, V> Deref for AHashMap<K, V> {
        type Target = HashMap<K, V>;
        fn deref(&self) -> &HashMap<K, V> {
            &self.0
        }
    }

    impl<K, V> DerefMut for AHashMap<K, V> {
        fn deref_mut(&mut self) -> &mut HashMap<K, V> {
            &mut self.0
        }
    }
}

pub mod hash_set {
    use std::collections::HashSet;
    use std::ops::{Deref, DerefMut};

    pub struct AHashSet<T>(HashSet<T>);

    impl<T> AHashSet<T> {
        pub fn new() -> Self {
            AHashSet(HashSet::new())
        }

        pub fn with_capacity(capacity: usize) -> Self {
            AHashSet(HashSet::with_capacity(capacity))
        }
    }

    impl<T> Default for AHashSet<T> {
        fn default() -> Self {
            AHashSet(HashSet::new())
        }
    }

    impl<T> Deref for AHashSet<T> {
        type Target = HashSet<T>;
        fn deref(&self) -> &HashSet<T> {
            &self.0
        }
    }

    impl<T> DerefMut for AHashSet<T> {
        fn deref_mut(&mut self) -> &mut HashSet<T> {
            &mut self.0
        }
    }
}

pub use hash_map::AHashMap;
pub use hash_set::AHashSet;
