// Generic types that keep a `Weak` of their parameter: the slab behind it is of one type.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

struct Entry<T> {
    item: Weak<T>,
    from: u32,
}

struct Cache<T> {
    entries: HashMap<u32, Entry<T>>,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Self { entries: HashMap::new() }
    }
}

impl<T> Cache<T> {
    fn record(&mut self, key: u32, item: &Arc<T>, from: u32) {
        if let Some(existing) = self.entries.get_mut(&key)
            && existing.item.strong_count() > 0
        {
            existing.from = from;
            return;
        }
        self.entries.insert(key, Entry { item: Arc::downgrade(item), from });
    }

    fn lookup(&mut self, key: u32) -> Option<(Arc<T>, u32)> {
        let entry = self.entries.get(&key)?;
        let from = entry.from;
        entry.item.upgrade().map(|item| (item, from))
    }

    fn live(&self) -> usize {
        self.entries.values().filter(|e| e.item.strong_count() > 0).count()
    }

    fn prune(&mut self) {
        let dead: Vec<u32> = self.entries.iter().filter(|(_, e)| e.item.strong_count() == 0).map(|(k, _)| *k).collect();
        for key in dead {
            self.entries.remove(&key);
        }
    }
}

struct Image {
    size: u32,
}

impl Drop for Image {
    fn drop(&mut self) {
        println!("image {} gone", self.size);
    }
}

struct Name(String);

impl Drop for Name {
    fn drop(&mut self) {
        println!("name gone");
    }
}

fn main() {
    let mut images: Cache<Image> = Cache::default();
    let mut names: Cache<Name> = Cache::default();
    let kept = Arc::new(Image { size: 4 });
    images.record(1, &kept, 10);
    {
        let dropped = Arc::new(Image { size: 8 });
        images.record(2, &dropped, 20);
        println!("{} {}", images.live(), Arc::strong_count(&dropped));
    }
    let name = Arc::new(Name(String::from("x")));
    names.record(1, &name, 1);
    images.prune();
    println!("{}", images.entries.len());
    if let Some((image, from)) = images.lookup(1) {
        println!("{} {from} {}", image.size, Arc::strong_count(&kept));
    }
    println!("{} {}", images.lookup(2).is_none(), names.lookup(1).map_or(0, |(n, _)| n.0.len()));
}
