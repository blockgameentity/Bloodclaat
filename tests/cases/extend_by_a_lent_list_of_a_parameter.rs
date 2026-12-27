// `extend(&other.items)` of a list whose elements are of a type parameter that is `Copy`, as regex-syntax's sets.
use std::fmt::Debug;

trait Interval: Clone + Copy + Debug + Default + Eq + Ord {
    fn low(&self) -> u32;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    low: u32,
    high: u32,
}
impl Interval for Range {
    fn low(&self) -> u32 { self.low }
}

#[derive(Clone, Debug)]
struct Ranges<I> {
    items: Vec<I>,
    folded: bool,
}

impl<I: Interval> Ranges<I> {
    fn union(&mut self, other: &Ranges<I>) {
        if other.items.is_empty() || self.items == other.items {
            return;
        }
        self.items.extend(&other.items);
        self.items.sort();
        self.folded = self.folded && other.folded;
    }
    fn lowest(&self) -> Option<u32> { self.items.first().map(|i| i.low()) }
}

fn main() {
    let mut a = Ranges { items: vec![Range { low: 5, high: 9 }], folded: true };
    let b = Ranges { items: vec![Range { low: 1, high: 2 }, Range { low: 7, high: 8 }], folded: false };
    a.union(&b);
    println!("{:?} {:?}", a, a.lowest());
    println!("{}", b.items.len());
}
