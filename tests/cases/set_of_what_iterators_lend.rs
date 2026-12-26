// A set whose operators collect copies of what its own iterators lend; the last item an iterator lends; a
// part of a list sorted by a cached key; the hash of what an iterator lends.
use std::collections::HashSet;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{BitAnd, BitOr};

trait Same<K: ?Sized> {
    fn same(&self, key: &K) -> bool;
}

impl<Q: ?Sized + Eq, K: ?Sized + std::borrow::Borrow<Q>> Same<K> for Q {
    fn same(&self, key: &K) -> bool {
        *self == *key.borrow()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Slot<T> {
    at: usize,
    value: T,
}

impl<T> Slot<T> {
    fn value_ref(&self) -> &T {
        &self.value
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pack<T> {
    items: Vec<Slot<T>>,
}

struct Iter<'a, T> {
    iter: std::slice::Iter<'a, Slot<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.iter.next().map(Slot::value_ref)
    }
    fn last(mut self) -> Option<&'a T> {
        self.iter.next_back().map(Slot::value_ref)
    }
}

struct Common<'a, T> {
    iter: Iter<'a, T>,
    other: &'a Pack<T>,
}

impl<'a, T: Eq + Hash> Iterator for Common<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        while let Some(item) = self.iter.next() {
            if self.other.contains(item) {
                return Some(item);
            }
        }
        None
    }
}

impl<T: fmt::Debug + Eq + Hash> fmt::Debug for Common<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(Common { iter: self.other.iter(), other: self.other }).finish()
    }
}

impl<T> Pack<T> {
    fn iter(&self) -> Iter<'_, T> {
        Iter { iter: self.items.iter() }
    }

    fn contains<Q: ?Sized + Same<T>>(&self, q: &Q) -> bool {
        self.items.iter().any(|x| q.same(&x.value))
    }

    fn common<'a>(&'a self, other: &'a Pack<T>) -> Common<'a, T> {
        Common { iter: self.iter(), other }
    }

    fn with_items<F: FnOnce(&mut [Slot<T>])>(&mut self, f: F) {
        f(&mut self.items)
    }

    fn sort_by_key<K: Ord, F: FnMut(&T) -> K>(&mut self, mut key: F) {
        self.with_items(move |items| {
            items.sort_by_cached_key(move |a| key(&a.value));
        });
    }
}

impl<T: Hash> Hash for Pack<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.items.len().hash(state);
        for x in self.iter() {
            x.hash(state);
        }
    }
}

impl<T> FromIterator<T> for Pack<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        Pack { items: it.into_iter().enumerate().map(|(at, value)| Slot { at, value }).collect() }
    }
}

impl<T: Eq + Hash + Clone> BitAnd<&Pack<T>> for &Pack<T> {
    type Output = Pack<T>;
    fn bitand(self, other: &Pack<T>) -> Pack<T> {
        self.common(other).cloned().collect()
    }
}

impl<T: Eq + Hash + Clone> BitOr<&Pack<T>> for &Pack<T> {
    type Output = Pack<T>;
    fn bitor(self, other: &Pack<T>) -> Pack<T> {
        self.iter().chain(other.iter()).cloned().collect()
    }
}

fn main() {
    let a = ["pear".to_string(), "fig".to_string(), "apple".to_string()].into_iter().collect::<Pack<String>>();
    let b = ["fig".to_string(), "kiwi".to_string(), "pear".to_string()].into_iter().collect::<Pack<String>>();
    println!("{:?}", &a & &b);
    println!("{:?}", &a | &b);
    println!("{:?}", a.common(&b));
    let end = a.iter().last();
    println!("{:?}", end);
    let it = b.iter();
    println!("{:?}", it.last());
    let mut c = &a | &b;
    c.sort_by_key(|x| x.len());
    println!("{:?}", c);
    let mut seen = HashSet::new();
    println!("{} {}", seen.insert(a.clone()), seen.insert(b));
    println!("{}", seen.insert(a));
}
