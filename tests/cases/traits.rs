//! Traits of the crate: calls through a bound, default methods, supertraits, associated types and
//! constants, functions without `self`, and impls on primitives and generic types.

/// Something with an area.
pub trait Shape {
    /// What `scaled` is measured in.
    type Unit;
    const SIDES: u32;

    fn area(&self) -> u32;
    fn scaled(&self, by: u32) -> Self::Unit;

    fn describe(&self) -> u32 {
        self.area() * 100 + Self::SIDES
    }
}

pub struct Square(pub u32);
pub struct Triangle {
    base: u32,
    height: u32,
}

impl Shape for Square {
    type Unit = u64;
    const SIDES: u32 = 4;

    fn area(&self) -> u32 {
        self.0 * self.0
    }

    fn scaled(&self, by: u32) -> u64 {
        u64::from(self.area()) * u64::from(by)
    }
}

impl Shape for Triangle {
    type Unit = u32;
    const SIDES: u32 = 3;

    fn area(&self) -> u32 {
        self.base * self.height / 2
    }

    fn scaled(&self, by: u32) -> u32 {
        self.area() * by
    }

    fn describe(&self) -> u32 {
        7
    }
}

pub trait Named {
    fn name(&self) -> String;
}

pub trait Greet: Named {
    fn greet(&self, to: &str) -> String;
}

pub struct Dog;

impl Named for Dog {
    fn name(&self) -> String {
        String::from("rex")
    }
}

impl Greet for Dog {
    fn greet(&self, to: &str) -> String {
        format!("woof {to}")
    }
}

pub trait Zero {
    fn zero() -> Self;
    fn is_zero(&self) -> bool;
}

impl Zero for u32 {
    fn zero() -> u32 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl Zero for i64 {
    fn zero() -> i64 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

pub trait Push<T> {
    fn put(&mut self, item: T);
    fn finish(self) -> u32;
}

pub struct Count {
    seen: u32,
    last: u8,
}

impl Push<u8> for Count {
    fn put(&mut self, item: u8) {
        self.seen += 1;
        self.last = item;
    }
    fn finish(self) -> u32 {
        self.seen * 1000 + u32::from(self.last)
    }
}

/// A trait implemented for every `Wrapper`, whatever it holds.
pub trait Depth {
    fn depth(&self) -> u32;
}

pub struct Wrapper<T>(pub T);

impl Depth for u8 {
    fn depth(&self) -> u32 {
        0
    }
}

impl<T: Depth> Depth for Wrapper<T> {
    fn depth(&self) -> u32 {
        self.0.depth() + 1
    }
}

fn deep<D: Depth>(d: D) -> u32 {
    d.depth()
}

fn total<S: Shape>(shapes: &[S]) -> u32 {
    let mut sum = 0;
    for s in shapes {
        sum += s.area() + S::SIDES;
    }
    sum
}

fn scaled<S: Shape>(s: &S) -> S::Unit {
    s.scaled(3)
}

fn hello<G: Greet>(g: &G) -> String {
    let mut out = g.name();
    out.push_str(&g.greet("you"));
    out.push_str(&format!("{}\n", deep(Wrapper(Wrapper(3u8)))));
    out
}

fn describe(s: &impl Shape) -> u32 {
    s.describe()
}

/// A local typed by an associated type of the `impl Trait` argument.
fn measures(s: &impl Shape) -> usize {
    let both = [s.scaled(1), s.scaled(2)];
    both.len()
}

fn zeros<Z: Zero>(v: &[Z]) -> (u32, bool) {
    let mut n = 0;
    for x in v {
        if x.is_zero() {
            n += 1;
        }
    }
    (n, Z::zero().is_zero())
}

fn fill<P: Push<u8>>(mut p: P) -> u32 {
    p.put(1);
    p.put(2);
    p.finish()
}

pub fn run() -> String {
    let squares = [Square(2), Square(3)];
    let t = Triangle { base: 6, height: 5 };
    let mut out = format!("{} {} {}\n", total(&squares), scaled(&squares[1]), scaled(&t));
    out.push_str(&format!("{} {} {}\n", describe(&squares[0]), describe(&t), t.describe()));
    out.push_str(&format!("{} {}\n", hello(&Dog), Dog.name()));
    let (a, b) = zeros(&[0u32, 4, 0]);
    let (c, d) = zeros(&[5i64]);
    out.push_str(&format!("{a} {b} {c} {d} {}\n", u32::zero()));
    let count = Count { seen: 0, last: 0 };
    out.push_str(&format!("{} {}\n", fill(count), Square::SIDES));
    out.push_str(&format!("{} {}\n", measures(&squares[0]), measures(&t)));
    out
}
