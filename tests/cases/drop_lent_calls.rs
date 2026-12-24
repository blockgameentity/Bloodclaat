use std::collections::{BTreeMap, HashMap};

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn table() {
    let mut t: HashMap<u32, Vec<Noisy>> = HashMap::new();
    t.entry(1).or_default().push(Noisy(10));
    t.entry(1).or_default().push(Noisy(11));
    t.entry(2).or_insert_with(|| vec![Noisy(12)]).push(Noisy(13));
    println!("held {} {} {}", t.len(), t[&1].len(), t[&2].len());
    // By key: a hash map ends its values in no order two runs share.
    drop(t.remove(&1));
    drop(t.remove(&2));
}

fn made(n: u32) -> Noisy {
    println!("make {}", n);
    Noisy(n)
}

fn slot() {
    let mut s: Option<Noisy> = None;
    s.get_or_insert_with(|| made(20)).0 += 1;
    s.get_or_insert_with(|| made(30)).0 += 1;
    println!("has {}", s.is_some_and(|n| n.0 > 21));
    let mut lists: Option<Vec<Noisy>> = None;
    lists.get_or_insert_with(Vec::new).push(Noisy(25));
    lists.get_or_insert_with(Vec::new).push(Noisy(26));
    println!("listed {}", lists.map(|l| l.len()).unwrap_or(0));
}

fn tree() {
    let mut t: BTreeMap<u32, Noisy> = BTreeMap::new();
    t.insert(3, Noisy(33));
    t.insert(4, Noisy(34));
    if let Some(n) = t.get_mut(&3) {
        n.0 += 100;
    }
    for (k, v) in t.range(..4) {
        println!("in {} {}", k, v.0);
    }
    let last = t.range(..).next_back().map(|(k, _)| *k);
    println!("last {}", last.unwrap_or(0));
    let old = t.insert(4, Noisy(44));
    println!("old {}", old.is_some_and(|n| n.0 == 34));
    let gone = t.remove(&3);
    println!("gone {}", gone.is_none_or(|n| n.0 == 0));
    std::mem::forget(t);
}

fn options() {
    let none: Option<Vec<Noisy>> = None;
    let some = Some(vec![Noisy(50)]);
    println!("lens {} {}", none.unwrap_or_default().len(), some.unwrap_or_default().len());
    let deep: Option<Option<Noisy>> = Some(Some(Noisy(51)));
    let flat = deep.flatten();
    println!("flat {}", flat.is_some());
}

fn main() {
    table();
    println!("-");
    slot();
    println!("-");
    tree();
    println!("-");
    options();
    println!("-");
    println!("after");
}
