// `get` of a slice by a range that a parameter or a field holds.
use std::ops::Range;

struct Source<'b> {
    slice: &'b [u8],
}

impl<'b> Source<'b> {
    fn part(&self, range: &Range<usize>) -> &'b [u8] {
        self.slice.get(range.clone()).unwrap()
    }
}

struct Span {
    bounds: Range<usize>,
}

struct Message<'a> {
    kind: u8,
    payload: &'a [u8],
}

fn main() {
    let bytes = vec![1u8, 2, 3, 4];
    let s = Source { slice: &bytes };
    let span = Span { bounds: 1..3 };
    let m = Message { kind: 4, payload: s.part(&span.bounds) };
    let over = span.bounds.start..9;
    println!("{} {:?} {:?} {:?}", m.kind, m.payload, bytes.get(over), bytes.get(span.bounds.clone()));
}
