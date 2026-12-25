// The bounds of a range with an open end, copied out and kept, as clap's RangedI64ValueParser
// narrows its range by a RangeTo.
use std::ops::{Bound, RangeBounds, RangeFull, RangeTo};

fn main() {
    let to: RangeTo<i64> = ..7;
    let low: Bound<i64> = to.start_bound().cloned();
    let high = to.end_bound().cloned();
    println!("{low:?} {high:?}");
    let all: RangeFull = ..;
    let from = all.start_bound().cloned();
    let until: Bound<i64> = all.end_bound().cloned();
    println!("{:?} {:?}", from as Bound<i64>, until);
}
