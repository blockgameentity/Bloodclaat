use std::convert::TryFrom;
use std::marker::PhantomData;
use std::ops::{Bound, RangeBounds};

#[derive(Clone)]
struct Ranged<T: TryFrom<i64> + Clone = i64> {
    bounds: (Bound<i64>, Bound<i64>),
    target: PhantomData<T>,
}

impl<T: TryFrom<i64> + Clone> Ranged<T> {
    fn new() -> Self {
        Self::from(..)
    }

    fn holds(&self, n: i64) -> bool {
        self.bounds.contains(&n)
    }
}

impl<T: TryFrom<i64> + Clone, B: RangeBounds<i64>> From<B> for Ranged<T> {
    fn from(range: B) -> Self {
        Self {
            bounds: (range.start_bound().cloned(), range.end_bound().cloned()),
            target: Default::default(),
        }
    }
}

fn keep(r: Ranged<u32>) -> Ranged<u32> {
    r
}

fn narrow(r: Ranged<u8>) -> Ranged<u8> {
    r
}

fn main() {
    let all = keep(Ranged::new());
    let small = keep(Ranged::from(1..5));
    let low = narrow(Ranged::from(..=3));
    println!("{} {} {}", all.holds(-9), small.holds(7), small.holds(1));
    println!("{} {}", low.holds(3), low.holds(4));
}
