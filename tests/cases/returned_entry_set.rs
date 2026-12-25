// A `&mut` into a map's entry that a function answers with, assigned through.
use std::collections::{BTreeMap, HashMap};

struct Table {
    counts: BTreeMap<String, u64>,
    names: HashMap<u64, String>,
}

fn count<'a>(k: &str, t: &'a mut Table) -> &'a mut u64 {
    t.counts.entry(k.to_owned()).or_insert(0)
}

fn name(t: &mut Table, id: u64) -> &mut String {
    if id > 100 {
        panic!("no name for {id}");
    }
    t.names.entry(id).or_default()
}

fn either<'a>(t: &'a mut Table, long: bool) -> &'a mut u64 {
    if long {
        count("long", t)
    } else {
        count("short", t)
    }
}

fn main() {
    let mut t = Table { counts: BTreeMap::new(), names: HashMap::new() };
    *count("a", &mut t) = 1;
    *count("a", &mut t) = 2;
    let key = String::from("b");
    *count(&key, &mut t) = t.counts["a"] + 5;
    *name(&mut t, 7) = String::from("seven");
    *name(&mut t, 7) = format!("{}!", t.names[&7]);
    *either(&mut t, true) = 9;
    *either(&mut t, false) = 8;
    println!("{:?} {:?}", t.counts, t.names.get(&7));
}
