//! A trait over what a collection is filled with, as `tokio_stream`'s `FromStreamPriv<T> for Vec<T>`: the methods take
//! the collection and an item, and the last hands the collection over with `mem::take`.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::mem;

pub trait Fill<T> {
    type Held;
    fn start(lower: usize) -> Self::Held;
    fn extend(held: &mut Self::Held, item: T) -> bool;
    fn finish(held: &mut Self::Held) -> Self;
}

impl<T> Fill<T> for Vec<T> {
    type Held = Vec<T>;
    fn start(lower: usize) -> Vec<T> {
        Vec::with_capacity(lower)
    }
    fn extend(held: &mut Vec<T>, item: T) -> bool {
        held.push(item);
        true
    }
    fn finish(held: &mut Vec<T>) -> Vec<T> {
        mem::take(held)
    }
}

impl<T> Fill<T> for VecDeque<T> {
    type Held = VecDeque<T>;
    fn start(lower: usize) -> VecDeque<T> {
        VecDeque::with_capacity(lower)
    }
    fn extend(held: &mut VecDeque<T>, item: T) -> bool {
        held.push_back(item);
        true
    }
    fn finish(held: &mut VecDeque<T>) -> VecDeque<T> {
        mem::take(held)
    }
}

impl<T: Ord> Fill<T> for BTreeSet<T> {
    type Held = BTreeSet<T>;
    fn start(_lower: usize) -> BTreeSet<T> {
        BTreeSet::new()
    }
    fn extend(held: &mut BTreeSet<T>, item: T) -> bool {
        held.insert(item);
        true
    }
    fn finish(held: &mut BTreeSet<T>) -> BTreeSet<T> {
        mem::take(held)
    }
}

impl<K: Ord, V> Fill<(K, V)> for BTreeMap<K, V> {
    type Held = BTreeMap<K, V>;
    fn start(_lower: usize) -> BTreeMap<K, V> {
        BTreeMap::new()
    }
    fn extend(held: &mut BTreeMap<K, V>, (key, value): (K, V)) -> bool {
        held.insert(key, value);
        true
    }
    fn finish(held: &mut BTreeMap<K, V>) -> BTreeMap<K, V> {
        mem::take(held)
    }
}

impl<T: Eq + Hash> Fill<T> for HashSet<T> {
    type Held = HashSet<T>;
    fn start(lower: usize) -> HashSet<T> {
        HashSet::with_capacity(lower)
    }
    fn extend(held: &mut HashSet<T>, item: T) -> bool {
        held.insert(item);
        true
    }
    fn finish(held: &mut HashSet<T>) -> HashSet<T> {
        mem::take(held)
    }
}

impl<K: Eq + Hash, V> Fill<(K, V)> for HashMap<K, V> {
    type Held = HashMap<K, V>;
    fn start(lower: usize) -> HashMap<K, V> {
        HashMap::with_capacity(lower)
    }
    fn extend(held: &mut HashMap<K, V>, (key, value): (K, V)) -> bool {
        held.insert(key, value);
        true
    }
    fn finish(held: &mut HashMap<K, V>) -> HashMap<K, V> {
        mem::take(held)
    }
}

pub fn filled<T, U: Fill<T>>(items: Vec<T>) -> U {
    let mut held = U::start(items.len());
    for item in items {
        if !U::extend(&mut held, item) {
            break;
        }
    }
    U::finish(&mut held)
}

fn main() {
    let list: Vec<u32> = filled(vec![3, 1, 2]);
    let queue: VecDeque<String> = filled(vec!["a".to_string(), "b".to_string()]);
    let set: BTreeSet<u32> = filled(vec![3, 1, 3]);
    let map: BTreeMap<u32, String> = filled(vec![(2, "two".to_string()), (1, "one".to_string())]);
    println!("{list:?} {queue:?} {set:?} {map:?}");
    let seen: HashSet<String> = filled(vec!["x".to_string(), "x".to_string()]);
    let by: HashMap<u8, u8> = filled(vec![(1, 2), (1, 3)]);
    println!("{} {} {}", seen.len(), by.len(), by[&1]);
}
