use std::ops::{Index, IndexMut};

struct First;
struct Second;

impl<A, B> Index<First> for (A, B) {
    type Output = A;
    fn index(&self, _: First) -> &A { &self.0 }
}
impl<A, B> IndexMut<First> for (A, B) {
    fn index_mut(&mut self, _index: First) -> &mut A {
        let (a, ..) = self;
        a
    }
}
impl<A, B, C> Index<First> for (A, B, C) {
    type Output = A;
    fn index(&self, _: First) -> &A { &self.0 }
}
impl<A, B, C> IndexMut<First> for (A, B, C) {
    fn index_mut(&mut self, _index: First) -> &mut A {
        let (a, ..) = self;
        a
    }
}
impl<A, B> Index<Second> for (A, B) {
    type Output = B;
    fn index(&self, _: Second) -> &B { &self.1 }
}
impl<A, B> IndexMut<Second> for (A, B) {
    fn index_mut(&mut self, _index: Second) -> &mut B {
        let (_, b, ..) = self;
        b
    }
}

fn main() {
    let mut two = (1u64, "x".to_string());
    let mut three = (10u64, 20u64, 30u64);
    two[First] += 4;
    two[Second].push('y');
    three[First] = two.0 + 1;
    println!("{} {} {}", two.0, two.1, three.0);
}
