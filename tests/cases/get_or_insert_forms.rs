use std::collections::HashMap;
use std::sync::Mutex;

static SEEN: Mutex<Option<HashMap<u64, u32>>> = Mutex::new(None);

fn tally(m: &Mutex<Option<(u32, Vec<u32>)>>, k: u32) -> usize {
    let mut guard = m.lock().unwrap();
    let (n, list) = guard.get_or_insert_with(|| (0, Vec::new()));
    *n += 1;
    list.push(k);
    list.len() + *n as usize
}


fn ask(k: u64) -> Option<u32> {
    if let Some(v) = SEEN.lock().unwrap().get_or_insert_with(Default::default).get(&k) {
        return Some(*v);
    }
    SEEN.lock().unwrap().get_or_insert_with(Default::default).insert(k, k as u32 + 1);
    None
}

fn main() {
    let m = Mutex::new(None);
    println!("{} {}", tally(&m, 1), tally(&m, 2));
    println!("{:?} {:?}", ask(3), ask(3));
}
