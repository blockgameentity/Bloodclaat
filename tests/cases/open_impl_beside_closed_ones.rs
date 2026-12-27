// An impl for a generic type under a bound beside impls for types that do not meet it, and a field of a `Copy`
// parameter handed to a function that only knows it as a number: moxcms' `Rgb`.
use std::ops::Add;

trait Raise<R> {
    type Output;
    fn raise(self, by: R) -> Self::Output;
}

trait Real: Copy {
    fn power(self, by: Self) -> Self;
}

impl Real for f32 {
    fn power(self, by: f32) -> f32 {
        (0..by as u32).fold(1.0, |a, _| a * self)
    }
}

impl Real for f64 {
    fn power(self, by: f64) -> f64 {
        (0..by as u32).fold(1.0, |a, _| a * self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rgb<T> {
    r: T,
    g: T,
    b: T,
}

macro_rules! whole {
    ($($t:ty),*) => { $(impl Raise<$t> for Rgb<$t> {
        type Output = Rgb<$t>;
        fn raise(self, by: $t) -> Rgb<$t> {
            Rgb { r: self.r.pow(by as u32), g: self.g.pow(by as u32), b: self.b.pow(by as u32) }
        }
    })* };
}

whole!(u8, i32);

impl<T: Real> Raise<T> for Rgb<T> {
    type Output = Rgb<T>;
    fn raise(self, by: T) -> Rgb<T> {
        Rgb { r: self.r.power(by), g: self.g.power(by), b: self.b.power(by) }
    }
}

fn least<T: Add<Output = T> + PartialOrd>(a: T, b: T) -> T {
    if a < b { a } else { b }
}

impl<T> Rgb<T>
where
    T: Add<Output = T> + PartialOrd + Copy,
{
    fn min(&self, most: T) -> Rgb<T> {
        Rgb { r: least(self.r, most), g: least(self.g, most), b: least(self.b, most) }
    }
    fn min_p(&self, most: Rgb<T>) -> Rgb<T> {
        Rgb { r: least(self.r, most.r), g: least(self.g, most.g), b: least(self.b, most.b) }
    }
}

fn main() {
    let a = Rgb { r: 1u8, g: 2, b: 3 };
    println!("{:?} {:?}", a.raise(2), a.min(2));
    println!("{:?}", Rgb { r: -1i32, g: 2, b: 3 }.raise(3));
    println!("{:?}", Rgb { r: 1.5f32, g: 2.0, b: 3.0 }.raise(2.0));
    println!("{:?}", Rgb { r: 1.5f64, g: 2.0, b: 3.0 }.raise(3.0).min_p(Rgb { r: 9.0, g: 1.0, b: 27.0 }));
}
