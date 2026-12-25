//@ gap: an array in a key of a BTreeMap or BTreeSet
use std::collections::{BTreeMap, BTreeSet};

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct Tag {
    bytes: [u8; 2],
}

fn ids() -> usize {
    let mut data: BTreeMap<(usize, [u8; 2]), u32> = BTreeMap::new();
    for (address, id) in [(1, 1u8), (2, 1), (2, 2), (3, 1)] {
        data.insert((address, [id, id]), u32::from(id));
    }
    data.len()
}

fn tags() -> usize {
    let mut seen: BTreeSet<Tag> = BTreeSet::new();
    seen.insert(Tag { bytes: [1, 2] });
    seen.len()
}

fn pairs() -> usize {
    let found: BTreeSet<[u8; 2]> = [1u8, 2, 1].iter().map(|&n| [n, n]).collect();
    found.len()
}

fn words() -> usize {
    let mut names: BTreeSet<(u8, u32)> = BTreeSet::new();
    names.insert((2, 1));
    names.insert((2, 1));
    names.len()
}

pub fn run() -> String {
    format!("{} {} {} {}", ids(), tags(), pairs(), words())
}
