//! `BTreeMap::range` with bounds that are a value: a range held in a local, as victory-gpu's
//! `release_boxed`, and a pair of `Bound`, as rangemap. Bounds that cross panic as Rust's do.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

fn keys<R: Iterator<Item = (u32, u8)>>(found: R) -> String {
    found.map(|(a, b)| format!("{a}.{b}")).collect::<Vec<_>>().join(" ")
}

fn release(data: &mut BTreeMap<(usize, u64), u32>, address: usize) {
    let range = (address, u64::MIN)..=(address, u64::MAX);
    while let Some((&key, _)) = data.range(range.clone()).next() {
        data.remove(&key);
    }
}

fn main() {
    let mut map: BTreeMap<u32, u32> = BTreeMap::new();
    for k in [1, 3, 5, 7, 9] {
        map.insert(k, k * 10);
    }
    let show = |found: Vec<(&u32, &u32)>| {
        found.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ")
    };
    let inner = 3..7;
    let closed = 3..=7;
    let from = 5..;
    let to = ..5;
    let through = ..=5;
    let empty = 5..5;
    println!("[{}] [{}]", show(map.range(inner.clone()).collect()), show(map.range(closed).collect()));
    println!("[{}] [{}] [{}]", show(map.range(from).collect()), show(map.range(to).collect()), show(map.range(through).collect()));
    println!("[{}] [{}]", show(map.range(empty).collect()), show(map.range(..).collect()));
    println!("[{}]", show(map.range((Bound::Excluded(3), Bound::Included(7))).collect()));
    println!("[{}]", show(map.range((Bound::Unbounded, Bound::Excluded(7))).collect()));
    let pair = (Bound::Included(4), Bound::Unbounded);
    println!("[{}]", show(map.range(pair).collect()));
    if let Some((k, v)) = map.range(pair).next() {
        println!("first {k} {v}");
    }
    if let Some((k, _)) = map.range((Bound::Unbounded, Bound::Excluded(7))).next_back() {
        println!("last {k}");
    }
    let set: BTreeSet<(u32, u8)> = [(1, 1), (2, 1), (2, 9), (3, 0)].into_iter().collect();
    let two = (2, u8::MIN)..=(2, u8::MAX);
    println!("[{}]", keys(set.range(two).copied()));

    let mut data = BTreeMap::new();
    for (address, id) in [(1, 1u64), (2, 1), (2, 2), (3, 1)] {
        data.insert((address, id), address as u32);
    }
    release(&mut data, 2);
    println!("{}", data.len());

    let crossed = (Bound::Excluded(5), Bound::Excluded(5));
    println!("[{}]", show(map.range(crossed).collect()));
}
