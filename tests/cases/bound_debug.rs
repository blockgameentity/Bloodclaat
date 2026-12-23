// `{:?}` of a range's bound, as clap says which values a number may take.
use std::ops::Bound;
fn show(b: Bound<u64>) -> String {
    format!("{b:?} {:?}", Some(b))
}
pub fn run() -> String {
    format!("{} {} {}", show(Bound::Included(3)), show(Bound::Excluded(4)), show(Bound::Unbounded))
}
