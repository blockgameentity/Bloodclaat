//! Values of a `BTreeMap` are changed through the `&mut` that `entry` and `get_mut` hand out.
use std::collections::BTreeMap;

#[derive(Default, Debug)]
struct Stats {
    hits: u32,
    names: Vec<String>,
}

struct Census {
    by_name: BTreeMap<String, Stats>,
    sizes: BTreeMap<usize, u32>,
    total: u32,
}

impl Census {
    fn count(&mut self, name: &str) {
        *self.sizes.entry(name.len()).or_default() += 1;
        let stats = self.by_name.entry(name.to_string()).or_default();
        stats.hits += 1;
        stats.names.push(format!("{name}{}", stats.hits));
        self.total += 1;
    }
}

fn step(m: &mut BTreeMap<u32, Vec<u32>>, k: u32) -> Option<()> {
    m.entry(k % 3).or_insert_with(Vec::new).push(k);
    m.entry(9).or_insert(vec![1]);
    m.entry(k).or_insert(Vec::new()).push(k.checked_sub(2)?);
    Some(())
}

fn bump(c: &mut Census, name: &str) {
    let Some(stats) = c.by_name.get_mut(name) else {
        c.total += 1000;
        return;
    };
    stats.hits += 10;
}

fn hashed(m: &mut std::collections::HashMap<u32, u32>, k: u32) -> bool {
    let Some(v) = m.get_mut(&k) else { return false };
    *v += 1;
    true
}

pub fn run() -> String {
    let mut c = Census { by_name: BTreeMap::new(), sizes: BTreeMap::new(), total: 0 };
    for n in ["bb", "a", "bb", "ccc"] {
        c.count(n);
    }
    let mut m = BTreeMap::new();
    let done: Vec<_> = (0..5).map(|k| step(&mut m, k).is_some()).collect();
    m.get_mut(&9).unwrap().push(7);
    if let Some(v) = m.get_mut(&9) {
        v.push(10);
    }
    if let Some(v) = m.get_mut(&100) {
        v.push(11);
    }
    match m.get_mut(&1) {
        Some(v) => v.push(12),
        None => c.total += 100,
    }
    bump(&mut c, "a");
    bump(&mut c, "zz");
    let mut h = std::collections::HashMap::new();
    h.insert(1, 2);
    c.total += u32::from(hashed(&mut h, 1)) + u32::from(hashed(&mut h, 2));
    c.total += h[&1];
    {
        let nine = m.get_mut(&9).expect("there");
        nine.push(8);
    }
    let mut out = format!("{} {done:?}", c.total);
    for (name, stats) in &c.by_name {
        out += &format!(" {name}={} {:?}", stats.hits, stats.names);
    }
    for (size, n) in &c.sizes {
        out += &format!(" {size}:{n}");
    }
    for (k, v) in &m {
        out += &format!(" {k}->{v:?}");
    }
    out
}
