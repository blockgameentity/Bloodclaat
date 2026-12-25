//! A key of a `BTreeMap` or `BTreeSet` that is a struct or enum of the program with arrays in
//! it, as victory-gpu's table of views.
use std::collections::{BTreeMap, BTreeSet};

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct Tag {
    at: u8,
    bytes: [u8; 2],
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum View {
    Constant(u64, u32),
    Shader(usize, Option<[u32; 10]>),
    Sampler([u32; 13]),
}

fn tags() -> String {
    let mut seen: BTreeSet<Tag> = BTreeSet::new();
    seen.insert(Tag { at: 1, bytes: [2, 0] });
    seen.insert(Tag { at: 1, bytes: [1, 9] });
    seen.insert(Tag { at: 0, bytes: [7, 7] });
    seen.iter().map(|t| format!("{}{}", t.at, t.bytes[0])).collect()
}

fn views() -> String {
    let mut index: BTreeMap<View, u32> = BTreeMap::new();
    index.insert(View::Sampler([3; 13]), 1);
    index.insert(View::Shader(4, Some([1; 10])), 2);
    index.insert(View::Shader(4, None), 3);
    index.insert(View::Constant(9, 9), 4);
    index.insert(View::Shader(4, Some([0; 10])), 5);
    let found = index.get(&View::Shader(4, Some([1; 10]))).copied().unwrap_or(0);
    let order: Vec<u32> = index.values().copied().collect();
    format!("{found} {order:?}")
}

fn main() {
    println!("{} {}", tags(), views());
}
