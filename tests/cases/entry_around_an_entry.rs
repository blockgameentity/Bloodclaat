// An entry that holds another entry, which holds the map: methods that take `self` by value change the
// map, and one that takes `self` by value answers a `&mut` into it.
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Bucket<K, V> {
    key: K,
    value: V,
}

#[derive(Debug)]
struct Core<K, V> {
    entries: Vec<Bucket<K, V>>,
}

struct Occupied<'a, K, V> {
    map: &'a mut Core<K, V>,
    index: usize,
}

impl<'a, K: Clone, V: Clone> Occupied<'a, K, V> {
    fn new(map: &'a mut Core<K, V>, index: usize) -> Self {
        Occupied { map, index }
    }

    fn swap_remove(self) -> V {
        self.map.entries.swap_remove(self.index).value
    }

    fn move_to(self, to: usize) {
        let b = self.map.entries.remove(self.index);
        self.map.entries.insert(to, b);
    }

    fn into_bucket(self) -> &'a mut Bucket<K, V> {
        &mut self.map.entries[self.index]
    }
}

struct Outer<'a, K, V> {
    inner: Occupied<'a, K, V>,
    asked: u32,
}

impl<'a, K: Clone, V: Clone> Outer<'a, K, V> {
    fn new(map: &'a mut Core<K, V>, index: usize) -> Self {
        Outer { inner: Occupied::new(map, index), asked: 3 }
    }

    fn remove(self) -> V {
        self.inner.swap_remove()
    }

    fn move_to(self, to: usize) {
        self.inner.move_to(to)
    }

    fn asked(&self) -> u32 {
        self.asked
    }
}

fn take(core: &mut Core<String, usize>, index: usize) -> usize {
    Outer::new(core, index).remove()
}

fn main() {
    let mut core = Core { entries: Vec::new() };
    for (i, k) in ["a", "b", "c", "d"].iter().enumerate() {
        core.entries.push(Bucket { key: k.to_string(), value: i * 10 });
    }
    println!("{}", take(&mut core, 1));
    println!("{:?}", core);
    Outer::new(&mut core, 0).move_to(2);
    println!("{}", Outer::new(&mut core, 0).asked());
    println!("{:?}", core);
    let mut seen: HashMap<String, usize> = HashMap::new();
    for b in &core.entries {
        *seen.entry(b.key.clone()).or_insert(0) += b.value;
    }
    println!("{}", seen["a"]);
}
