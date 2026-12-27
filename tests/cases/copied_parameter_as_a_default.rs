// A part of `self` whose type is a copied parameter, handed over as the value for a `None`: the parameter is known for
// `Copy` by a trait above its bound, or by the bound itself, and is there alone, in an `Option` and in a pair.
trait Plain: Copy {}
impl Plain for u8 {}
impl Plain for char {}

struct Slots<T> {
    all: Vec<T>,
    other: T,
    maybe: Option<T>,
    both: (T, u8),
}

impl<T: Plain> Slots<T> {
    fn at(&self, i: usize) -> T { self.all.get(i).copied().unwrap_or(self.other) }
    fn or_maybe(&self, i: usize) -> Option<T> { self.all.get(i).copied().or(self.maybe) }
    fn pair(&self, i: usize) -> (T, u8) { self.all.get(i).map(|x| (*x, 1)).unwrap_or(self.both) }
}

impl<T: Copy> Slots<T> {
    fn last(&self) -> T { self.all.last().copied().unwrap_or(self.other) }
    fn checked(&self, i: usize) -> T { self.all.get(i).copied().ok_or(i).unwrap_or(self.both.0) }
}

fn or<T: Plain>(x: Option<T>, other: T) -> T { x.unwrap_or(other) }

fn main() {
    let n = Slots { all: vec![1u8, 2], other: 9, maybe: Some(7), both: (5, 6) };
    let c = Slots { all: vec![], other: '-', maybe: None, both: ('+', 3) };
    println!("{} {} {:?} {:?} {:?} {:?}", n.at(1), n.at(2), n.or_maybe(0), n.or_maybe(4), n.pair(0), n.pair(2));
    println!("{} {:?} {:?} {} {}", c.at(0), c.or_maybe(0), c.pair(0), c.last(), c.checked(1));
    println!("{} {} {} {}", n.last(), n.checked(5), or(None, n.other), or(Some('x'), c.other));
}
