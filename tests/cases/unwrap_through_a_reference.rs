//! `unwrap` of a local that names a reference to an `Option` of a reference.
use std::collections::HashMap;
#[derive(Debug, Clone, PartialEq)]
struct Data { name: &'static str, n: u32 }
struct Made { data: Option<Data> }
impl Made { fn new(d: &Data) -> Made { Made { data: Some(d.clone()) } } fn synthetic() -> Made { Made { data: None } } }
struct OneOf { name: String, synthetic: bool }
fn build(all: Vec<Data>, ones: &[OneOf]) -> Vec<Made> {
    let mut out = Vec::new();
    for one in ones {
        let data = &all.iter().find(|d| d.name == one.name);
        if one.synthetic { assert!(data.is_none()); out.push(Made::synthetic()) } else { let m = Made::new(data.unwrap()); out.push(m); }
    }
    out
}
fn main() {
    let ones = [OneOf { name: "a".to_string(), synthetic: false }, OneOf { name: "z".to_string(), synthetic: true }];
    for m in build(vec![Data { name: "a", n: 4 }], &ones) { println!("{:?}", m.data.map(|d| (d.name, d.n))); }
}
