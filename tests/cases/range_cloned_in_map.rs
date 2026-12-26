//! A `Range`, which is not `Copy`, cloned out of a map's keys inside a `map`, and handed on by
//! value.
use std::collections::BTreeMap;
use std::ops::Range;

struct Table {
    ranges: Vec<(Range<u64>, u64)>,
    by_start: BTreeMap<u64, (Range<u64>, u64)>,
}

impl Table {
    fn overlapping(&self) -> Vec<(&Range<u64>, u64)> {
        let mut out = Vec::new();
        for (r, v) in &self.ranges {
            out.push((r, *v));
        }
        out
    }
}

fn uncovered(ranges: impl Iterator<Item = Range<u64>>, lo: u64, hi: u64) -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    let mut at = lo;
    for r in ranges {
        if r.start > at {
            out.push((at, r.start.min(hi)));
        }
        at = at.max(r.end);
    }
    if at < hi {
        out.push((at, hi));
    }
    out
}

fn main() {
    let t = Table { ranges: vec![(2..4, 1), (6..7, 2)], by_start: BTreeMap::from([(9, (9..12, 3))]) };
    for (a, b) in uncovered(t.overlapping().into_iter().map(|(r, _)| r.clone()), 0, 10) {
        println!("{a}..{b}");
    }
    let kept: Vec<Range<u64>> = t.by_start.values().map(|(r, _)| r.clone()).collect();
    println!("{:?} {}", kept, t.by_start.len());
}
