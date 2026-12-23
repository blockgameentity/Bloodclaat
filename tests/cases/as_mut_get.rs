use std::collections::HashMap;
use std::sync::Mutex;

struct E { age: u64, frame: u64 }

static MAP: Mutex<Option<HashMap<u64, E>>> = Mutex::new(None);

struct S { seen: Option<HashMap<u64, u64>> }

fn refresh(k: u64, age: u64) {
    if let Some(e) = MAP.lock().unwrap().as_mut().and_then(|m| m.get_mut(&k)) {
        e.age = age;
        e.frame += 1;
    }
}

fn rewritten(s: &mut S, addr: u64, now: u64) -> bool {
    let Some(then) = s.seen.as_mut().and_then(|s| s.get_mut(&addr)) else { return false };
    if *then == now {
        return false;
    }
    *then = now;
    true
}

fn bump(s: &mut S, addr: u64) -> u64 {
    match s.seen.as_mut().and_then(|s| s.get_mut(&addr)) {
        Some(n) => {
            *n += 1;
            *n
        }
        None => 0,
    }
}

pub fn run() -> String {
    *MAP.lock().unwrap() = Some(HashMap::from([(1, E { age: 0, frame: 0 })]));
    refresh(1, 7);
    refresh(2, 9);
    let mut s = S { seen: Some(HashMap::from([(3, 4)])) };
    let a = rewritten(&mut s, 3, 5);
    let b = rewritten(&mut s, 3, 5);
    let c = rewritten(&mut s, 8, 5);
    let n = bump(&mut s, 3) + bump(&mut s, 3) * 10 + bump(&mut s, 8) * 100;
    s.seen = None;
    let d = rewritten(&mut s, 3, 5);
    let m = MAP.lock().unwrap();
    let e = &m.as_ref().unwrap()[&1];
    format!("{} {} {a} {b} {c} {d} {n}", e.age, e.frame)
}
