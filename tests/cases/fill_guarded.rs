// `get_or_insert_with` and its kin behind a lock, with an early return while the `&mut` is held: what
// is written is stored back before the guard is released.
use std::collections::HashMap;
use std::sync::Mutex;

static MAP: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);
static COUNT: Mutex<Option<u32>> = Mutex::new(None);
static NAMES: Mutex<Option<Vec<String>>> = Mutex::new(None);

fn mark(key: u32, stop: bool) -> usize {
    let mut guard = MAP.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    if stop {
        return 99;
    }
    *map.entry(key).or_insert(0) += 1;
    map.len()
}

fn count(by: u32) -> u32 {
    let mut guard = COUNT.lock().unwrap();
    let total = guard.get_or_insert(100);
    *total += by;
    if by > 5 {
        return 0;
    }
    *total
}

fn name(n: &str) -> usize {
    let mut guard = NAMES.lock().unwrap();
    let names = guard.get_or_insert_default();
    if n.is_empty() {
        return 0;
    }
    names.push(n.to_string());
    names.len()
}

fn main() {
    println!("{} {} {} {}", mark(1, true), mark(1, false), mark(2, false), mark(1, false));
    println!("{}", MAP.lock().unwrap().as_ref().map_or(0, |m| m[&1]));
    println!("{} {} {}", count(2), count(7), count(1));
    println!("{} {} {}", name("a"), name(""), name("b"));
    println!("{}", NAMES.lock().unwrap().as_ref().map_or(0, |v| v.len()));
}
