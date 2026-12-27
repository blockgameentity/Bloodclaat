use std::ops::Range;

// `Option<&Self::Slice>` of a trait's method, where a block binds a list, as litemap's `StoreSlice`.
trait StoreSlice<K> {
    type Slice: ?Sized;
    fn range(&self, range: Range<usize>) -> Option<&Self::Slice>;
}

impl<K> StoreSlice<K> for [K] {
    type Slice = [K];
    fn range(&self, range: Range<usize>) -> Option<&[K]> {
        self.get(range)
    }
}

struct Short<K> {
    of: Vec<K>,
}

impl<K> StoreSlice<K> for Short<K> {
    type Slice = [K];
    fn range(&self, range: Range<usize>) -> Option<&Self::Slice> {
        self.of.get(range)
    }
}

fn main() {
    let all = [1u8, 2, 3, 4];
    println!("{:?} {:?}", all[..].range(1..3), all[..].range(3..9));
    let short = Short { of: vec!['a', 'b', 'c'] };
    println!("{:?} {:?}", short.range(0..2).map(|s| s.len()), short.range(2..5).is_none());
}
