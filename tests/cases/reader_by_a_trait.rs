//! The same step in a method of a trait and in one of the struct's own.

trait Source {
    fn byte(&mut self) -> Option<i64>;
}

struct ByTrait<'a> {
    left: &'a [u8],
}

impl Source for ByTrait<'_> {
    fn byte(&mut self) -> Option<i64> {
        let (first, rest) = self.left.split_first()?;
        self.left = rest;
        Some(i64::from(*first))
    }
}

struct Own<'a> {
    left: &'a [u8],
}

impl Own<'_> {
    fn byte(&mut self) -> Option<i64> {
        let (first, rest) = self.left.split_first()?;
        self.left = rest;
        Some(i64::from(*first))
    }
}

fn main() {
    let bytes = vec![7, 8];
    let mut own = Own { left: &bytes };
    println!("{:?} {:?} {:?}", own.byte(), own.byte(), own.byte());
    let mut source = ByTrait { left: &bytes[1..] };
    println!("{:?} {:?}", source.byte(), source.byte());
    println!("{:?} {:?}", source.left, bytes);
}
