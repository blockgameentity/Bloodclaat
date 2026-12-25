//@ gap: a `&mut` a function answers with, used other than assigned through
// A function answering a map's entry stands only as what an assignment calls.
use std::collections::BTreeMap;

fn count<'a>(k: u64, counts: &'a mut BTreeMap<u64, u64>) -> &'a mut u64 {
    counts.entry(k).or_insert(0)
}

fn main() {
    let mut counts = BTreeMap::new();
    println!("{}", count(1, &mut counts));
    println!("{counts:?}");
}
