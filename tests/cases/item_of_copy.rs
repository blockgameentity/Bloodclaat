// A generic type's constructor, reached through another's, given an iterator that runs a closure.
trait Bound: Copy + std::fmt::Debug { fn low(&self) -> u32; }
#[derive(Clone, Copy, Debug)] struct Span(u32);
impl Bound for Span { fn low(&self) -> u32 { self.0 } }
struct Set<I> { ranges: Vec<I>, }
impl<I: Bound> Set<I> {
    fn new<T: IntoIterator<Item = I>>(intervals: T) -> Set<I> {
        let mut ranges: Vec<I> = intervals.into_iter().collect();
        ranges.sort_by_key(|r| r.low());
        Set { ranges }
    }
}
struct Spans { set: Set<Span> }
impl Spans {
    fn new<J: IntoIterator<Item = Span>>(ranges: J) -> Spans { Spans { set: Set::new(ranges) } }
}
pub fn run() -> String {
    let from = [7u32, 2, 5];
    let made = Spans::new(from.iter().map(|x| Span(*x + 1)));
    let listed = Spans::new(vec![Span(9), Span(3)]);
    format!("{:?} {:?}", made.set.ranges, listed.set.ranges)
}
