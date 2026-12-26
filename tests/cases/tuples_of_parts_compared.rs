// Tuples written where they are compared, of lent parts of a type parameter and of more than four parts.
use std::cmp::Ordering;

trait Kept {
    fn size(&self) -> usize;
}

impl Kept for str {
    fn size(&self) -> usize {
        self.len()
    }
}

impl Kept for u32 {
    fn size(&self) -> usize {
        *self as usize
    }
}

struct Pair<A: Kept + ?Sized, B: Kept + ?Sized> {
    a: Box<A>,
    b: Box<B>,
}

impl<A: Kept + ?Sized, B: Kept + ?Sized> Pair<A, B> {
    fn a(&self) -> &A {
        &self.a
    }
    fn b(&self) -> &B {
        &self.b
    }
}

impl<A: Kept + PartialEq + ?Sized, B: Kept + PartialEq + ?Sized> PartialEq for Pair<A, B> {
    fn eq(&self, other: &Self) -> bool {
        (self.a(), self.b()).eq(&(other.a(), other.b()))
    }
}

impl<A: Kept + Eq + ?Sized, B: Kept + Eq + ?Sized> Eq for Pair<A, B> {}

impl<A: Kept + PartialOrd + ?Sized, B: Kept + PartialOrd + ?Sized> PartialOrd for Pair<A, B> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (self.a(), self.b()).partial_cmp(&(other.a(), other.b()))
    }
}

impl<A: Kept + Ord + ?Sized, B: Kept + Ord + ?Sized> Ord for Pair<A, B> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.a(), self.b()).cmp(&(other.a(), other.b()))
    }
}

#[derive(Clone, Copy)]
struct Five<A, B>(A, B, A, B, A);

impl<A: PartialEq + Copy, B: PartialEq + Copy> PartialEq for Five<A, B> {
    fn eq(&self, other: &Self) -> bool {
        (self.0, self.1, self.2, self.3, self.4).eq(&(other.0, other.1, other.2, other.3, other.4))
    }
}

impl<A: PartialOrd + Copy, B: PartialOrd + Copy> PartialOrd for Five<A, B> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (self.0, self.1, self.2, self.3, self.4).partial_cmp(&(other.0, other.1, other.2, other.3, other.4))
    }
}

fn pair(a: &str, b: u32) -> Pair<str, u32> {
    Pair { a: a.into(), b: Box::new(b) }
}

fn main() {
    let (x, y, z) = (pair("a", 12), pair("a", 13), pair("b", 0));
    println!("{} {} {}", x == y, x == pair("a", 12), x != z);
    println!("{:?} {:?} {:?}", x.cmp(&y), z.cmp(&y), x.partial_cmp(&z));
    println!("{}", x.a().size() + x.b().size());
    let (p, q) = (Five(1u8, 2.5f64, 3, 4.5, 5), Five(1u8, 2.5f64, 3, 4.5, 6));
    println!("{} {} {:?}", p == q, p == p, p.partial_cmp(&q));
    println!("{:?}", p.partial_cmp(&Five(1, f64::NAN, 0, 0.0, 0)));
    println!("{:?}", p.partial_cmp(&Five(0, f64::NAN, 0, 0.0, 0)));
}
