use std::collections::HashSet;
use std::sync::Mutex;

static SLOW: Mutex<Option<HashSet<u64>>> = Mutex::new(None);

fn leaves_early(x: u64, m: Option<u64>) -> u64 {
    let mut guard = SLOW.lock().unwrap();
    let set = guard.get_or_insert_with(HashSet::new);
    set.insert(x);
    let Some(m) = m else { return 0 };
    set.insert(m);
    set.len() as u64
}

fn dropped_after(x: u64) -> usize {
    let mut guard = SLOW.lock().unwrap();
    let set = guard.get_or_insert_with(HashSet::new);
    set.insert(x);
    let n = set.len();
    drop(guard);
    n
}

pub fn run() -> String {
    let out: Vec<u64> = Vec::new();
    let a = leaves_early(3, None);
    let b = leaves_early(4, Some(5));
    let c = dropped_after(6);
    let held = SLOW.lock().unwrap();
    let mut all: Vec<u64> = held.as_ref().unwrap().iter().copied().collect();
    all.sort();
    format!("{out:?} {a} {b} {c} {all:?}")
}
