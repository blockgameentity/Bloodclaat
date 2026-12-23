use std::collections::HashMap;

fn main() {
    let mut by_name: HashMap<String, [u64; 4]> = HashMap::new();
    for (name, k) in [("a", 1usize), ("b", 2), ("a", 1), ("a", 3)] {
        by_name.entry(name.to_string()).or_default()[k] += 1;
        by_name.entry(name.to_string()).or_insert([9; 4])[0] = k as u64;
    }
    for name in ["a", "b"] {
        println!("{name} {:?}", by_name[name]);
    }
}
