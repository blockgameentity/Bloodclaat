//! The values of a `BTreeMap`, walked in key order.
use std::collections::BTreeMap;

struct Tex {
    released: bool,
    name: String,
}

fn main() {
    let mut texs = BTreeMap::new();
    texs.insert(3u64, Tex { released: true, name: String::from("c") });
    texs.insert(1u64, Tex { released: false, name: String::from("a") });
    texs.insert(2u64, Tex { released: true, name: String::from("b") });
    let released = texs.values().filter(|t| t.released).count();
    let names: Vec<String> = texs.values().map(|t| t.name.clone()).collect();
    println!("{released} {names:?}");
    for t in texs.values() {
        print!("{};", t.name);
    }
    println!();
}
