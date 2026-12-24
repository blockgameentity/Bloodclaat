use std::collections::{BTreeMap, HashMap};

#[derive(Clone)]
struct Run { end: u64, off: Option<u64> }

fn split(runs: &mut BTreeMap<u64, Run>, start: u64, at: u64) {
    let head = runs.get_mut(&start).expect("found");
    let mut tail = head.clone();
    head.end = at;
    if let Some(offset) = &mut tail.off {
        *offset += at - start;
    }
    runs.insert(at, tail);
}

fn bump(m: &mut HashMap<u64, Run>, k: u64) -> u64 {
    let r = m.get_mut(&k).unwrap();
    r.end += 1;
    let n = r.end;
    m.insert(k + 1, Run { end: n, off: None });
    n
}

fn main() {
    let mut runs = BTreeMap::new();
    runs.insert(10, Run { end: 40, off: Some(2) });
    split(&mut runs, 10, 25);
    for (k, r) in &runs {
        println!("{k} {} {:?}", r.end, r.off);
    }
    let mut m = HashMap::new();
    m.insert(1, Run { end: 0, off: None });
    println!("{} {}", bump(&mut m, 1), bump(&mut m, 1));
    println!("{} {}", m.len(), m[&2].end);
}
