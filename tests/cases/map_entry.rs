use std::collections::btree_map::Entry;
use std::collections::hash_map::Entry as Slot;
use std::collections::{BTreeMap, HashMap};

fn add(m: &mut BTreeMap<String, Vec<u32>>, k: &str, v: u32) -> usize {
    match m.entry(k.to_string()) {
        Entry::Vacant(e) => {
            println!("new {}", e.key());
            let list = e.insert(Vec::new());
            list.push(v);
            list.len()
        }
        Entry::Occupied(mut e) => {
            e.get_mut().push(v);
            e.into_mut().len()
        }
    }
}

fn swap(m: &mut BTreeMap<u32, String>, k: u32, to: &str) -> String {
    match m.entry(k) {
        Entry::Occupied(mut o) => {
            println!("had {} at {}", o.get(), o.key());
            o.insert(to.to_string())
        }
        Entry::Vacant(v) => {
            v.insert(to.to_string());
            String::new()
        }
    }
}

fn first_seen(m: &mut BTreeMap<String, u32>, words: &[&str]) {
    for (i, w) in words.iter().enumerate() {
        if let Entry::Vacant(v) = m.entry(w.to_string()) {
            v.insert(i as u32);
        }
    }
}

fn bump(m: &mut HashMap<String, u32>, k: &str) -> bool {
    match m.entry(k.to_string()) {
        Slot::Occupied(mut o) => {
            *o.get_mut() += 1;
            false
        }
        Slot::Vacant(v) => {
            v.insert(1);
            true
        }
    }
}

fn default() -> Vec<u32> {
    println!("made");
    vec![0]
}

fn group(m: &mut BTreeMap<u32, Vec<u32>>, k: u32, v: u32) -> usize {
    m.entry(k).or_insert_with(default).push(v);
    m.entry(k + 10).or_default().push(v);
    let list = m.entry(k + 20).or_insert(vec![7]);
    list.push(v);
    list.len()
}

fn tally(t: &mut BTreeMap<String, u32>, h: &mut HashMap<String, Vec<u32>>, k: &str) {
    t.entry(k.to_string()).and_modify(|n| *n += 1).or_insert(1);
    h.entry(k.to_string()).and_modify(|v| v.push(2)).or_insert_with(|| {
        println!("fresh {k}");
        vec![1]
    });
    *t.entry("total".to_string()).or_insert(0) += 1;
}

fn take(m: &mut BTreeMap<u32, String>, k: u32) -> Option<String> {
    match m.entry(k) {
        Entry::Occupied(o) => Some(o.remove()),
        Entry::Vacant(_) => None,
    }
}

fn main() {
    let mut m = BTreeMap::new();
    println!("{} {} {}", add(&mut m, "a", 1), add(&mut m, "b", 2), add(&mut m, "a", 3));
    println!("{m:?}");
    let mut s = BTreeMap::new();
    println!("[{}] [{}]", swap(&mut s, 1, "one"), swap(&mut s, 1, "uno"));
    println!("{s:?}");
    let mut f = BTreeMap::new();
    first_seen(&mut f, &["x", "y", "x"]);
    println!("{f:?}");
    let mut h = HashMap::new();
    println!("{} {} {:?}", bump(&mut h, "k"), bump(&mut h, "k"), h.get("k").copied());
    let mut g = BTreeMap::new();
    println!("{} {}", group(&mut g, 1, 5), group(&mut g, 1, 6));
    println!("{g:?}");
    let mut t = BTreeMap::new();
    let mut hv = HashMap::new();
    tally(&mut t, &mut hv, "a");
    tally(&mut t, &mut hv, "a");
    tally(&mut t, &mut hv, "b");
    let mut shown: Vec<_> = hv.into_iter().collect();
    shown.sort();
    println!("{t:?} {shown:?}");
    let mut r = BTreeMap::new();
    r.insert(1, "x".to_string());
    println!("{:?} {:?} {r:?}", take(&mut r, 1), take(&mut r, 1));
}
