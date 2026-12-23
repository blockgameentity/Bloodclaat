use std::collections::HashMap;

#[derive(Debug, Default)]
struct Row {
    seen: u64,
    total: u64,
}

fn main() {
    let mut by_name: HashMap<String, [u64; 4]> = HashMap::new();
    let mut pairs: HashMap<String, (u64, u64)> = HashMap::new();
    let mut rows: HashMap<String, Row> = HashMap::new();
    for (name, k) in [("a", 1usize), ("b", 2), ("a", 1), ("a", 3)] {
        by_name.entry(name.to_string()).or_default()[k] += 1;
        by_name.entry(name.to_string()).or_insert([9; 4])[0] = k as u64;
        pairs.entry(name.to_string()).or_default().0 += k as u64;
        pairs.entry(name.to_string()).or_default().1 = k as u64;
        rows.entry(name.to_string()).or_default().total += k as u64;
        rows.entry(name.to_string()).or_default().seen += 1;
    }
    for name in ["a", "b"] {
        println!("{name} {:?} {:?} {:?}", by_name[name], pairs[name], rows[name]);
    }
}
