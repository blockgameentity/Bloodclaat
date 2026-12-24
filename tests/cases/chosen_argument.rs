use std::collections::HashMap;

struct U { vector: HashMap<u32, u32>, masks: HashMap<u32, u32>, hits: u32 }

fn push_span(out: &mut Vec<u64>, va: u64) { out.push(va); }

fn split(pending: &[u64], va: u64, pending_spans: &mut Vec<u64>, spans: &mut Vec<u64>) {
    push_span(if pending.contains(&va) { pending_spans } else { spans }, va);
}

fn locals(flag: bool, cursor: &mut u32) -> (Vec<u64>, Vec<u64>) {
    let mut sweep = Vec::new();
    let mut ranges = Vec::new();
    wrapped(if flag { &mut sweep } else { &mut ranges }, cursor, 3);
    wrapped(if flag { &mut ranges } else { &mut sweep }, cursor, 4);
    wrapped(match *cursor % 3 { 0 => &mut sweep, 1 => &mut ranges, _ => &mut sweep }, cursor, 5);
    (sweep, ranges)
}

fn wrapped(out: &mut Vec<u64>, cursor: &mut u32, x: u64) { out.push(x); *cursor += 1; }

fn receiver(u: &mut U, v: bool, k: u32) {
    if v { &mut u.vector } else { &mut u.masks }.insert(k, 9);
}


pub fn run() -> String {
    let mut a = Vec::new();
    let mut b = Vec::new();
    split(&[1], 1, &mut a, &mut b);
    split(&[1], 2, &mut a, &mut b);
    let mut c = 0;
    let (s, r) = locals(true, &mut c);
    let mut u = U { vector: HashMap::new(), masks: HashMap::new(), hits: 0 };
    receiver(&mut u, true, 7);
    receiver(&mut u, false, 8);
    let mut v: Vec<_> = u.vector.iter().collect();
    let mut m: Vec<_> = u.masks.iter().collect();
    v.sort();
    m.sort();
    format!("{a:?} {b:?} {c} {s:?} {r:?} {v:?} {m:?} {}", u.hits)
}
