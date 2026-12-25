use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

struct Epochs {
    live: Mutex<BTreeMap<u64, u32>>,
}

impl Epochs {
    fn end(&self, epoch: u64) {
        let mut l = self.live.lock().unwrap();
        if let Some(n) = l.get_mut(&epoch) {
            *n -= 1;
            if *n == 0 {
                l.remove(&epoch);
            }
        }
    }
}

struct Tracker {
    starts: HashMap<u32, u64>,
    by_start: BTreeMap<u64, Vec<u32>>,
}

impl Tracker {
    fn bind(&mut self, key: u32, start: u64) -> u32 {
        let mut found = 0;
        if let Some(old) = self.starts.get(&key).copied()
            && let Some(list) = self.by_start.get_mut(&old)
            && let Some(i) = list.iter().position(|e| *e == key)
        {
            found = list.swap_remove(i);
            if list.is_empty() {
                self.by_start.remove(&old);
            }
        }
        self.by_start.entry(start).or_default().push(key);
        self.starts.insert(key, start);
        found
    }

    fn forget(&mut self, key: u32) -> Option<u64> {
        let start = self.starts.remove(&key)?;
        let list = self.by_start.get_mut(&start)?;
        let i = list.iter().position(|e| *e == key)?;
        list.swap_remove(i);
        if list.is_empty() {
            self.by_start.remove(&start);
        }
        Some(start)
    }
}

fn main() {
    let e = Epochs { live: Mutex::new(BTreeMap::new()) };
    e.live.lock().unwrap().insert(3, 2);
    e.live.lock().unwrap().insert(4, 1);
    e.end(3);
    e.end(4);
    e.end(5);
    println!("{:?}", e.live.lock().unwrap());
    let mut t = Tracker { starts: HashMap::new(), by_start: BTreeMap::new() };
    println!("{} {}", t.bind(1, 10), t.bind(2, 10));
    println!("{}", t.bind(1, 20));
    println!("{:?}", t.by_start);
    println!("{:?} {:?}", t.forget(2), t.forget(7));
    println!("{:?}", t.by_start);
}
