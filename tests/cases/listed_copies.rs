use std::collections::HashSet;
use std::hash::Hash;

struct Seen<T> { set: HashSet<T> }

impl<T: Eq + Hash + Copy> Seen<T> {
    fn take<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for x in iter { self.set.insert(x); }
    }
    fn first(&self, x: T) -> bool { self.set.contains(&x) }
}

fn pairs<K: Copy, V: Copy, I: IntoIterator<Item = (K, V)>>(iter: I) -> Vec<V> {
    let mut out = Vec::new();
    for (_, v) in iter { out.push(v); }
    out
}

pub fn run() -> String {
    let mut s = Seen { set: HashSet::new() };
    s.take(vec![1u32, 2, 2]);
    let p = pairs(vec![(1u32, 5u64), (2, 6)]);
    format!("{} {} {p:?}", s.set.len(), s.first(2))
}
