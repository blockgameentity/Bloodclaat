use once_cell::sync::Lazy;
use std::sync::{Mutex, RwLock};

static SEEN: Lazy<Mutex<Vec<u64>>> = Lazy::new(Default::default);
static NAMES: Lazy<RwLock<Vec<String>>> = Lazy::new(Default::default);

fn main() {
    SEEN.lock().unwrap().push(1);
    SEEN.lock().unwrap().push(2);
    NAMES.write().unwrap().push("a".to_string());
    println!("{}{:?} {}", once_cell::run(), *SEEN.lock().unwrap(), NAMES.read().unwrap().len());
}
