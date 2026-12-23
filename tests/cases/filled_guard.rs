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

/// Closures that leave the owner alone do not keep the value from being held.
fn filled(state: &mut Option<Vec<u32>>, floor: u32) -> u32 {
    let list = state.get_or_insert_with(Vec::new);
    list.push(floor);
    let over = list.iter().filter(|x| **x > floor).count() as u32;
    let made = [1u32, 2].iter().map(|x| x + floor).sum::<u32>();
    list.push(over + made);
    list.len() as u32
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
    let n = filled(&mut state, 3);
    println!("{n} {:?}", state);
}
