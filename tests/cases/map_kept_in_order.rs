//! A map that keeps its order, in the shapes of indexmap: a list of entries behind two accessors, looked up
//! through `Equivalent`, which a key given by itself asks of itself, and room reserved by hand.
mod map {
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
            PartialEq::eq(self, key.borrow())
        }
    }

    #[derive(Clone)]
    pub struct Bucket<K, V> {
        key: K,
        value: V,
    }

    impl<K, V> Bucket<K, V> {
        fn refs(&self) -> (&K, &V) {
            (&self.key, &self.value)
        }
    }

    pub struct Core<K, V> {
        entries: Vec<Bucket<K, V>>,
    }

    pub struct Ordered<K, V> {
        core: Core<K, V>,
    }

    pub struct Iter<'a, K, V> {
        iter: std::slice::Iter<'a, Bucket<K, V>>,
    }

    impl<'a, K, V> Iter<'a, K, V> {
        fn new(entries: &'a [Bucket<K, V>]) -> Self {
            Iter { iter: entries.iter() }
        }
    }

    impl<'a, K, V> Iterator for Iter<'a, K, V> {
        type Item = (&'a K, &'a V);

        fn next(&mut self) -> Option<Self::Item> {
            self.iter.next().map(Bucket::refs)
        }
    }

    fn position<K, V, Q: ?Sized + Equivalent<K>>(key: &Q, entries: &[Bucket<K, V>]) -> Option<usize> {
        for (i, b) in entries.iter().enumerate() {
            if key.equivalent(&b.key) {
                return Some(i);
            }
        }
        None
    }

    impl<K, V> Core<K, V> {
        fn as_entries(&self) -> &[Bucket<K, V>] {
            &self.entries
        }

        fn reserve_entries(&mut self, additional: usize) {
            let try_add = usize::min(self.entries.capacity(), 64);
            if try_add > additional && self.entries.try_reserve_exact(try_add).is_ok() {
                return;
            }
            self.entries.reserve_exact(additional);
        }

        fn push_entry(&mut self, key: K, value: V) {
            if self.entries.len() == self.entries.capacity() {
                self.reserve_entries(1);
            }
            self.entries.push(Bucket { key, value });
        }

        fn insert_full(&mut self, key: K, value: V) -> (usize, Option<V>)
        where
            K: Eq,
        {
            match position(&key, &self.entries) {
                Some(i) => (i, Some(std::mem::replace(&mut self.entries[i].value, value))),
                None => {
                    self.push_entry(key, value);
                    (self.entries.len() - 1, None)
                }
            }
        }
    }

    impl<K, V> Ordered<K, V> {
        pub fn new() -> Self {
            Ordered { core: Core { entries: Vec::new() } }
        }

        fn as_entries(&self) -> &[Bucket<K, V>] {
            self.core.as_entries()
        }

        pub fn len(&self) -> usize {
            self.as_entries().len()
        }

        pub fn iter(&self) -> Iter<'_, K, V> {
            Iter::new(self.as_entries())
        }

        pub fn get<Q: ?Sized + Equivalent<K>>(&self, key: &Q) -> Option<&V> {
            if let Some(i) = position(key, self.as_entries()) {
                let entry = &self.as_entries()[i];
                Some(&entry.value)
            } else {
                None
            }
        }
    }

    impl<K: Eq, V> Ordered<K, V> {
        pub fn insert(&mut self, key: K, value: V) -> Option<V> {
            self.core.insert_full(key, value).1
        }
    }

    impl<K: Eq, V> Extend<(K, V)> for Ordered<K, V> {
        fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, iterable: I) {
            for (k, v) in iterable {
                self.insert(k, v);
            }
        }
    }
}

pub fn run() -> String {
    let mut m: map::Ordered<String, u32> = map::Ordered::new();
    let mut out = String::new();
    for (k, v) in [("z", 1), ("a", 2), ("m", 3), ("a", 4)] {
        out.push_str(&format!("{:?} ", m.insert(k.to_string(), v)));
    }
    m.extend(vec![("z".to_string(), 9), ("b".to_string(), 5)]);
    for (k, v) in m.iter() {
        out.push_str(&format!("{k}={v} "));
    }
    let numbers = {
        let mut n: map::Ordered<u64, Vec<u8>> = map::Ordered::new();
        n.insert(7, vec![1]);
        n.insert(7, vec![2, 3]);
        n
    };
    format!("{out}{} {:?} {:?} {:?} {}", m.len(), m.get("a"), m.get("q"), numbers.get(&7), numbers.len())
}
