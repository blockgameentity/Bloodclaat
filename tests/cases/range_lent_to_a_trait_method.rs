use std::fmt::Debug;

trait Interval: Clone + Copy + Debug + Ord + Default {
    fn lower(&self) -> u32;
    fn upper(&self) -> u32;
    fn create(lo: u32, hi: u32) -> Self;

    fn union(&self, other: &Self) -> Option<Self> {
        if other.lower() <= self.upper() + 1 && self.lower() <= other.upper() + 1 {
            Some(Self::create(self.lower().min(other.lower()), self.upper().max(other.upper())))
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    lo: u32,
    hi: u32,
}

impl Interval for Range {
    fn lower(&self) -> u32 {
        self.lo
    }
    fn upper(&self) -> u32 {
        self.hi
    }
    fn create(lo: u32, hi: u32) -> Self {
        Range { lo, hi }
    }
}

struct Set<I> {
    ranges: Vec<I>,
}

impl<I: Interval> Set<I> {
    fn canonicalize(&mut self) {
        self.ranges.sort();
        let mut canonical_index = 0;
        for next_index in 1..self.ranges.len() {
            let (before, after) = self.ranges.split_at_mut(next_index);
            let canonical = &mut before[canonical_index];
            let next = &after[0];

            if let Some(union) = canonical.union(next) {
                *canonical = union;
            } else {
                canonical_index += 1;
                if canonical_index != next_index {
                    before[canonical_index] = *next;
                }
            }
        }
        self.ranges.truncate(canonical_index + 1);
    }
}

fn main() {
    let r = |lo, hi| Range { lo, hi };
    let mut set = Set { ranges: vec![r(20, 21), r(1, 2), r(3, 5), r(9, 10), r(10, 12)] };
    set.canonicalize();
    println!("{:?}", set.ranges);
}
