use std::collections::HashMap;
use std::sync::Mutex;

static EVENTS: Mutex<Option<HashMap<u32, Vec<u32>>>> = Mutex::new(None);

struct S { first: Option<u32>, map: Option<HashMap<u32, u32>>, ids: [Option<u64>; 2], next: u64 }

fn b(s: &mut S) { s.map.as_mut().unwrap().insert(1, 2); }
fn c(s: &mut S) { s.map.get_or_insert_with(HashMap::new).insert(3, 4); }
fn d(s: &mut S) -> u64 { let id = *s.ids[1].get_or_insert_with(|| { s.next += 1; s.next }); id }
fn e(s: &mut S) { s.first.get_or_insert(9); }
fn f() { EVENTS.lock().unwrap().get_or_insert_with(HashMap::new).entry(1).or_default().push(5); }
fn g(s: &mut S) { let m = s.map.get_or_insert_with(HashMap::new); m.insert(7, 8); m.insert(8, 9); }
fn h(s: &mut S) { *s.first.get_or_insert(0) += 5; }

pub fn run() -> String {
    let mut s = S { first: None, map: None, ids: [None; 2], next: 0 };
    c(&mut s);
    b(&mut s);
    let x = d(&mut s);
    let y = d(&mut s);
    e(&mut s);
    g(&mut s);
    h(&mut s);
    f();
    let mut keys: Vec<u32> = s.map.as_ref().unwrap().keys().copied().collect();
    keys.sort();
    let n = EVENTS.lock().unwrap().as_ref().map(|m| m.len());
    format!("{x} {y} {:?} {keys:?} {n:?}", s.first)
}
