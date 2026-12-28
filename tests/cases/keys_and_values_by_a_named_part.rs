// An iterator that maps the step of a slice's iterator by a named method that shows a part, as
// `Keys` and `Values` of an index map, over type parameters; `get` that maps by the same method;
// `last` of such an iterator given whole.
use std::slice::Iter as Slots;

#[derive(Clone, Copy)]
struct Bucket<K, V> {
    key: K,
    value: V,
}

impl<K, V> Bucket<K, V> {
    fn key_ref(&self) -> &K {
        &self.key
    }
    fn value_ref(&self) -> &V {
        &self.value
    }
    fn refs(&self) -> (&K, &V) {
        (&self.key, &self.value)
    }
}

struct Pairs<'a, K, V> {
    iter: Slots<'a, Bucket<K, V>>,
}

impl<'a, K, V> Iterator for Pairs<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().map(Bucket::refs)
    }
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }
}

impl<K, V> DoubleEndedIterator for Pairs<'_, K, V> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back().map(Bucket::refs)
    }
}

struct Keys<'a, K, V> {
    iter: Slots<'a, Bucket<K, V>>,
}

impl<'a, K, V> Iterator for Keys<'a, K, V> {
    type Item = &'a K;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().map(Bucket::key_ref)
    }
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.iter.nth(n).map(Bucket::key_ref)
    }
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }
}

impl<K, V> DoubleEndedIterator for Keys<'_, K, V> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back().map(Bucket::key_ref)
    }
}

struct Values<'a, K, V> {
    iter: Slots<'a, Bucket<K, V>>,
}

impl<'a, K, V> Iterator for Values<'a, K, V> {
    type Item = &'a V;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().map(Bucket::value_ref)
    }
}

struct Core<K, V> {
    entries: Vec<Bucket<K, V>>,
}

struct Table<K, V> {
    core: Core<K, V>,
}

impl<K: PartialEq, V> Table<K, V> {
    fn new() -> Self {
        Table { core: Core { entries: Vec::new() } }
    }
    fn insert(&mut self, key: K, value: V) {
        match self.core.entries.iter_mut().find(|b| b.key == key) {
            Some(b) => b.value = value,
            None => self.core.entries.push(Bucket { key, value }),
        }
    }
    fn pairs(&self) -> Pairs<'_, K, V> {
        Pairs { iter: self.core.entries.iter() }
    }
    fn keys(&self) -> Keys<'_, K, V> {
        Keys { iter: self.core.entries.iter() }
    }
    fn values(&self) -> Values<'_, K, V> {
        Values { iter: self.core.entries.iter() }
    }
    fn key_at(&self, index: usize) -> Option<&K> {
        self.core.entries.get(index).map(Bucket::key_ref)
    }
}

fn main() {
    let mut t = Table::new();
    for (k, v) in [("pear", 3u32), ("fig", 5), ("plum", 8), ("fig", 13)] {
        t.insert(k.to_string(), v);
    }
    println!("{:?} {:?}", t.key_at(1), t.key_at(9));
    let mut keys = t.keys();
    println!("{:?}", keys.next());
    println!("{:?}", keys.next_back());
    println!("{:?}", keys.nth(0));
    println!("{:?}", keys.nth(0));
    let rest = t.keys();
    println!("{:?}", rest.last());
    let end = t.keys().last();
    println!("{end:?}");
    let end = t.pairs().last();
    if let Some((k, v)) = end {
        println!("{k} {v}");
    }
    for k in t.keys() {
        print!("{} ", k.len());
    }
    println!("{}", t.values().sum::<u32>());
    let held: Vec<&String> = t.keys().collect();
    println!("{held:?}");
    for (k, v) in t.pairs() {
        print!("{k}={v};");
    }
    println!();
}
