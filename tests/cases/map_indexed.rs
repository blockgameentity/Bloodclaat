use std::collections::{BTreeMap, HashMap};

struct Holder { last: u64, names: Vec<String> }

fn keep(v: u64) -> u64 { v + 1 }

pub fn run() -> String {
    let mut m: HashMap<String, u64> = HashMap::new();
    m.insert("a".to_string(), 5);
    let mut t: BTreeMap<u32, String> = BTreeMap::new();
    t.insert(1, "one".to_string());
    let mut l: HashMap<u32, Vec<u32>> = HashMap::new();
    l.insert(2, vec![1, 2]);
    let x = m["a"];
    m.insert("a".to_string(), x + 1);
    let y = m["a"];
    let name = t[&1].clone();
    t.insert(2, name.clone());
    let n = &t[&1];
    let mut h = Holder { last: 0, names: Vec::new() };
    h.last = m["a"];
    h.names.push(t[&2].clone());
    let z = keep(m["a"]);
    let list = l[&2].clone();
    let first = l[&2][0];
    format!("{x} {y} {name} {n} {} {:?} {z} {list:?} {first}", h.last, h.names)
}
