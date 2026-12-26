// A payload taken by `ref mut` and added to, in the operator of the type itself, as asn1-rs's Length.
use std::ops::AddAssign;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Length {
    Definite(usize),
    Indefinite,
}

impl AddAssign<usize> for Length {
    fn add_assign(&mut self, rhs: usize) {
        match *self {
            Length::Definite(ref mut lhs) => *lhs += rhs,
            Length::Indefinite => (),
        }
    }
}

fn main() {
    let mut a = Length::Definite(3);
    a += 4;
    let mut b = Length::Indefinite;
    b += 4;
    println!("{a:?} {b:?}");
}
