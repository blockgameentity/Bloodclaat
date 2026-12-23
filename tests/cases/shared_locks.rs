//! A `Mutex` or `RwLock` that one value owns is a slot, so what holds it can sit in an `Arc` as a plain value.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

struct Stats {
    seen: Mutex<HashMap<u32, String>>,
    log: RwLock<Vec<u32>>,
    name: String,
}

struct Counter {
    hits: Mutex<u32>,
}

impl Stats {
    fn add(&self, k: u32, v: &str) -> usize {
        let mut seen = self.seen.lock().unwrap();
        seen.insert(k, v.to_string());
        self.log.write().unwrap().push(k);
        seen.len()
    }

    fn total(&self) -> u32 {
        let log = self.log.read().unwrap();
        let again = self.log.read().unwrap();
        let mut sum = 0;
        for x in log.iter() {
            sum += *x;
        }
        sum + again.len() as u32
    }
}

fn bump(c: &Counter, by: u32) {
    *c.hits.lock().unwrap() += by;
}

pub fn run() -> String {
    let stats = Arc::new(Stats { seen: Mutex::new(HashMap::new()), log: RwLock::new(Vec::new()), name: "s".to_string() });
    let other = Arc::clone(&stats);
    let a = stats.add(1, "a");
    let b = other.add(2, "b");
    let c = Counter { hits: Mutex::new(0) };
    bump(&c, 3);
    bump(&c, 4);
    let shared = Mutex::new(5u32);
    let both = Arc::new(shared);
    let second = both.clone();
    *second.lock().unwrap() += 1;
    let h = *c.hits.lock().unwrap();
    let v = *both.lock().unwrap();
    format!("{a} {b} {} {} {h} {v} {}", stats.total(), other.name, Arc::strong_count(&both))
}
