use std::collections::HashMap;
use std::sync::Mutex;

static SEEN: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

fn count(k: u32) -> u32 {
    let mut guard = SEEN.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    *map.entry(k).or_insert(0) += 1;
    map[&k]
}

fn size(state: &mut Option<Vec<u32>>, x: u32) -> usize {
    let list = state.get_or_insert_with(|| Vec::with_capacity(4));
    list.push(x);
    let n = list.len();
    n
}

fn main() {
    let a = count(1);
    let b = count(2);
    let c = count(1);
    println!("{a} {b} {c}");
    let mut state = None;
    let a = size(&mut state, 3);
    let b = size(&mut state, 4);
    println!("{a} {b} {:?}", state);
}
