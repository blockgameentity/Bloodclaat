use std::collections::HashMap;
use std::sync::Mutex;

static SEEN: Mutex<Option<HashMap<u64, Vec<u64>>>> = Mutex::new(None);
static COUNT: Mutex<Option<HashMap<u64, u64>>> = Mutex::new(None);
static SLOTS: Mutex<Option<Vec<Vec<u64>>>> = Mutex::new(None);

fn add(k: u64, v: u64) -> usize {
    let mut all = SEEN.lock().unwrap();
    let list = all.get_or_insert_with(HashMap::new).entry(k).or_default();
    list.push(v);
    let n = list.len();
    n
}

fn count(k: u64) -> u64 {
    let mut guard = COUNT.lock().unwrap();
    let n = guard.get_or_insert_default().entry(k).or_default();
    *n += 1;
    *n
}

fn slot(w: usize, v: u64) -> u64 {
    let mut all = SLOTS.lock().unwrap();
    let list = &mut all.get_or_insert_with(|| vec![Vec::new(), Vec::new()])[w];
    list.push(v);
    list.iter().sum()
}

fn local(seen: &mut Option<HashMap<u64, u64>>, k: u64) -> u64 {
    let n = seen.get_or_insert_default().entry(k).or_default();
    *n += 3;
    *n
}

fn main() {
    println!("{} {} {}", add(1, 5), add(1, 6), add(2, 7));
    println!("{} {} {}", count(1), count(1), count(2));
    println!("{} {} {}", slot(0, 2), slot(0, 3), slot(1, 4));
    let mut seen = None;
    println!("{} {}", local(&mut seen, 4), local(&mut seen, 4));
    println!("{}", seen.map_or(0, |m| m.len()));
}
