//! Derived comparisons over a field whose generic type writes them by hand, which `@derive` cannot see.
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy)]
pub struct Padding<T: Copy>(T);

impl<T: Copy> Hash for Padding<T> {
    fn hash<H: Hasher>(&self, _state: &mut H) {}
}

impl<T: Copy> PartialEq for Padding<T> {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl<T: Copy> Eq for Padding<T> {}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Record {
    pad: Padding<u8>,
    wide: Padding<[i32; 3]>,
    words: [u8; 2],
    value: u32,
}

fn record(pad: u8, value: u32) -> Record {
    Record { pad: Padding(pad), wide: Padding([value as i32; 3]), words: [1, 2], value }
}

pub fn run() -> String {
    let same = record(1, 5) == record(9, 5);
    let other = record(1, 5) == record(1, 6);
    let mut seen = HashSet::new();
    for (pad, value) in [(1, 5), (2, 5), (3, 6), (4, 6), (5, 7)] {
        seen.insert(record(pad, value));
    }
    format!("{same} {other} {}\n", seen.len())
}
