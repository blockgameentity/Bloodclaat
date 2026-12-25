use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug)]
struct Target {
    hits: u32,
}

struct Shards {
    one: Mutex<Option<HashMap<usize, Target>>>,
}

impl Shards {
    fn with_mut<R>(&self, key: usize, f: impl FnOnce(&mut Target) -> R) -> Option<R> {
        let mut guard = self.one.lock().unwrap();
        let target = guard.as_mut()?.get_mut(&key)?;
        Some(f(target))
    }

    fn remove(&self, key: usize) -> Option<Target> {
        let mut guard = self.one.lock().unwrap();
        guard.as_mut()?.remove(&key)
    }

    fn add(&self, key: usize) {
        let mut guard = self.one.lock().unwrap();
        guard.get_or_insert_with(HashMap::new).insert(key, Target { hits: key as u32 });
    }
}

fn main() {
    let s = Shards { one: Mutex::new(None) };
    println!("{:?}", s.remove(1));
    s.add(1);
    s.add(2);
    let r = s.with_mut(1, |t| {
        t.hits += 10;
        t.hits
    });
    println!("{:?} {:?}", r, s.with_mut(3, |t| t.hits));
    println!("{:?} {:?} {:?}", s.remove(1), s.remove(1), s.remove(2));
}
