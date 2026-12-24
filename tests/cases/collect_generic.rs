use std::collections::{BTreeMap, VecDeque};
use std::iter::FromIterator;

struct Count(u32);

impl Count {
    fn evens<T: FromIterator<u32>>(&self) -> T {
        (0..self.0).filter(|n| n % 2 == 0).collect()
    }
}

fn pairs<T: FromIterator<(u32, u32)>>(n: u32) -> T {
    (0..n).map(|i| (i, i * i)).collect::<T>()
}

fn tried<T: FromIterator<u32>>(n: u32) -> Result<T, u32> {
    (0..n).map(|i| if i < 9 { Ok(i) } else { Err(i) }).collect()
}

pub fn run() -> String {
    let c = Count(7);
    let a: Vec<u32> = c.evens();
    let b: VecDeque<u32> = c.evens();
    let m: BTreeMap<u32, u32> = pairs(3);
    let t: Result<Vec<u32>, u32> = tried(3);
    let e: Result<Vec<u32>, u32> = tried(12);
    format!("{a:?} {} {m:?} {t:?} {e:?}", b.len())
}
