//! `Eq` and `Hash` of structs that keep a reference to a value of a type parameter, lent or `&mut`.
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, Hash)]
struct Wrapped<'r, R: ?Sized>(&'r mut R);

#[derive(Debug, PartialEq, Eq, Hash)]
struct Pair<'a, T> {
    first: &'a T,
    at: usize,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct State {
    seed: u64,
}

impl<'r> Wrapped<'r, State> {
    fn seed(&self) -> u64 {
        self.0.seed
    }
}

pub fn run() -> String {
    let (mut x, mut y, mut z) = (State { seed: 1 }, State { seed: 1 }, State { seed: 7 });
    let seven = Wrapped(&mut z);
    let (one, two) = (Wrapped(&mut x), Wrapped(&mut y));
    let (same, other) = (one == two, one == seven);
    let a = State { seed: 2 };
    let b = State { seed: 2 };
    let mut seen = HashSet::new();
    let fresh = (seen.insert(Pair { first: &a, at: 1 }), seen.insert(Pair { first: &b, at: 1 }), seen.insert(Pair { first: &b, at: 2 }));
    format!("{} {} {} {:?} {}", seven.seed(), same, other, fresh, seen.len())
}
