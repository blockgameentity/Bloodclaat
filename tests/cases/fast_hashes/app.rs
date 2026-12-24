// The forms of `ahash`'s maps and sets that the program uses: made, filled, looked up, changed in
// place, behind a lock, in a static made on first use, and in an `Option` made when first needed.
use ahash::{AHashMap, AHashSet};
use std::sync::{LazyLock, Mutex, RwLock};

static INDEX: LazyLock<AHashMap<&'static str, Vec<(&'static str, usize)>>> = LazyLock::new(|| {
    let mut index: AHashMap<&'static str, Vec<(&'static str, usize)>> = AHashMap::new();
    for (at, name) in ["open", "read", "close"].iter().enumerate() {
        index.entry("file").or_default().push((name, at));
    }
    index
});

struct Shard(Mutex<Option<AHashSet<usize>>>);

struct Table {
    waiters: RwLock<AHashMap<usize, u32>>,
    done: AHashSet<usize>,
}

impl Shard {
    fn grant(&self, at: usize) -> bool {
        self.0.lock().unwrap().get_or_insert_with(AHashSet::new).insert(at)
    }
}

fn main() {
    let found = INDEX.get("file").and_then(|exports| exports.iter().find(|(at, _)| *at == "read"));
    println!("{} {}", found.is_some(), INDEX.len());

    let shard = Shard(Mutex::new(None));
    println!("{} {} {}", shard.grant(3), shard.grant(3), shard.grant(4));

    let mut table = Table { waiters: RwLock::new(AHashMap::default()), done: AHashSet::with_capacity(8) };
    table.waiters.write().unwrap().insert(1, 10);
    *table.waiters.write().unwrap().entry(1).or_insert(0) += 5;
    *table.waiters.write().unwrap().entry(2).or_insert(7) += 1;
    println!("{:?} {:?}", table.waiters.read().unwrap().get(&1), table.waiters.read().unwrap().get(&2));
    println!("{}", table.done.insert(9));
    println!("{} {}", table.done.contains(&9), table.done.len());
    table.done.remove(&9);
    println!("{}", table.done.is_empty());

    let mut counts: AHashMap<u64, u32> = AHashMap::with_capacity(4);
    for n in [5u64, 6, 5, 5] {
        *counts.entry(n).or_default() += 1;
    }
    if let Some(c) = counts.get_mut(&6) {
        *c += 100;
    }
    let mut pairs: Vec<(u64, u32)> = counts.iter().map(|(k, v)| (*k, *v)).collect();
    pairs.sort();
    println!("{pairs:?} {:?} {}", counts.remove(&5), counts.contains_key(&5));
}
