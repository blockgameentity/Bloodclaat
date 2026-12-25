//! A `BTreeMap` and `BTreeSet` with arrays in their keys, alone and in a tuple, as victory-gpu's
//! private data by object and GUID: order of iteration, range, first and last, remove.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

type Iid = [u8; 16];

static PRIVATE: Mutex<BTreeMap<(usize, Iid), Vec<u8>>> = Mutex::new(BTreeMap::new());

struct Views {
    seen: BTreeMap<(bool, [u32; 14], [u32; 14]), u32>,
}

fn private(address: usize) -> usize {
    let mut data = PRIVATE.lock().unwrap();
    for (at, id) in [(address, 9u8), (address + 1, 1), (address, 2), (address - 1, 3)] {
        data.insert((at, [id; 16]), vec![id, id]);
    }
    let has = data.contains_key(&(address, [2; 16]));
    let got = data.get(&(address, [9; 16])).map_or(0, |v| v.len());
    let keys = (address, [u8::MIN; 16])..=(address, [u8::MAX; 16]);
    let mut removed = 0;
    while let Some((&key, _)) = data.range(keys.clone()).next() {
        data.remove(&key);
        removed += 1;
    }
    usize::from(has) * 1000 + got * 100 + removed * 10 + data.len()
}

fn shapes() -> u32 {
    let mut views = Views { seen: BTreeMap::new() };
    views.seen.insert((false, [1; 14], [0; 14]), 4);
    views.seen.insert((true, [0; 14], [2; 14]), 5);
    views.seen.get(&(true, [0; 14], [2; 14])).copied().unwrap_or(0)
}

fn counts() -> String {
    let mut counts: BTreeMap<[u8; 4], usize> = BTreeMap::new();
    for pixel in [[9, 0, 0, 1], [1, 2, 3, 4], [9, 0, 0, 1], [1, 2, 3, 3]] {
        *counts.entry(pixel).or_insert(0) += 1;
    }
    let mut out = String::new();
    for (pixel, n) in &counts {
        out.push_str(&format!("{}{}:{} ", pixel[0], pixel[3], n));
    }
    out
}

fn ends() -> String {
    let mut set: BTreeSet<[u32; 2]> = BTreeSet::new();
    set.insert([7, 1]);
    set.insert([3, 9]);
    set.insert([3, 2]);
    let first = set.first().map_or(0, |a| a[1]);
    let last = set.last().map_or(0, |a| a[0]);
    set.remove(&[3, 2]);
    let next = set.range([3, 0]..).next().map_or(0, |a| a[1]);
    let back = set.range(..[7, 0]).next_back().map_or(0, |a| a[1]);
    let all: Vec<u32> = set.iter().map(|a| a[0] * 10 + a[1]).collect();
    format!("{first} {last} {next} {back} {all:?}")
}

#[derive(Clone, Default, PartialEq)]
struct Held {
    by: BTreeMap<[u8; 4], u32>,
}

fn held() -> String {
    let mut a = Held::default();
    a.by.insert([1, 2, 3, 4], 5);
    let b = a.clone();
    a.by.insert([0, 0, 0, 0], 6);
    format!("{} {} {}", a.by.len(), b.by.len(), a == b)
}

fn main() {
    println!("{} {} {}{} {}", private(100), shapes(), counts(), ends(), held());
}
