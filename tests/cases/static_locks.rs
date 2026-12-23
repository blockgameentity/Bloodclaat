//! A `static` `Mutex` or `RwLock` is one slot, made on the first use; its holders share it.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, RwLock};

static TOTAL: Mutex<u64> = Mutex::new(10);
static NAMES: RwLock<Vec<String>> = RwLock::new(Vec::new());
static SEEN: LazyLock<Mutex<HashMap<u32, u32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn add(to: &Mutex<u64>, by: u64) {
    *to.lock().unwrap() += by;
}

fn see(k: u32) -> u32 {
    let mut seen = SEEN.lock().unwrap();
    *seen.entry(k).or_insert(0) += 1;
    *seen.get(&k).unwrap()
}

pub fn run() -> String {
    add(&TOTAL, 5);
    *TOTAL.lock().unwrap() += 1;
    NAMES.write().unwrap().push("a".to_string());
    NAMES.write().unwrap().push("b".to_string());
    let both = {
        let first = NAMES.read().unwrap();
        let second = NAMES.read().unwrap();
        first.len() + second.len()
    };
    let n = see(1) + see(2) + see(1);
    format!("{} {both} {} {n}", *TOTAL.lock().unwrap(), NAMES.read().unwrap().join("+"))
}
