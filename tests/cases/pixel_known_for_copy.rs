// A pixel over a part that is `Copy` by a trait above its bound: each part goes into a closure as a copy, and a trait's
// `&Self` is lent also by an impl for what copies.
trait Part: Copy + PartialEq + std::fmt::Debug {
    const MOST: Self;
}

impl Part for u8 {
    const MOST: u8 = 255;
}

impl Part for f32 {
    const MOST: f32 = 1.0;
}

trait Pixel: Copy {
    type Sub: Part;
    fn first<'a>(of: &'a [Self]) -> &'a Self;
    fn channels(&self) -> &[Self::Sub];
    fn apply<F: FnMut(Self::Sub) -> Self::Sub>(&mut self, f: F);
    fn map<F: FnMut(Self::Sub) -> Self::Sub>(&self, f: F) -> Self;
    fn apply2<F: FnMut(Self::Sub, Self::Sub) -> Self::Sub>(&mut self, other: &Self, f: F);
}

macro_rules! pixels {
    ($($name:ident $n:literal)*) => { $(
        #[derive(Clone, Copy, PartialEq, Debug)]
        struct $name<T>([T; $n]);

        impl<T: Part> Pixel for $name<T> {
            type Sub = T;

            fn first<'a>(of: &'a [$name<T>]) -> &'a $name<T> {
                assert!(of.len() > 0);
                &of[0]
            }

            fn channels(&self) -> &[T] {
                &self.0
            }

            fn apply<F: FnMut(T) -> T>(&mut self, mut f: F) {
                for v in &mut self.0 {
                    *v = f(*v)
                }
            }

            fn map<F: FnMut(T) -> T>(&self, f: F) -> $name<T> {
                let mut this = (*self).clone();
                this.apply(f);
                this
            }

            fn apply2<F: FnMut(T, T) -> T>(&mut self, other: &$name<T>, mut f: F) {
                for (a, &b) in self.0.iter_mut().zip(other.0.iter()) {
                    *a = f(*a, b)
                }
            }
        }
    )* };
}

pixels! { Rgb 3 Luma 1 }

fn most<P: Pixel>(p: &P) -> P {
    p.map(|v| if v == p.channels()[0] { P::Sub::MOST } else { v })
}

fn copied<P: Pixel>(of: &[P]) -> P {
    *P::first(of)
}

fn main() {
    let mut p = Rgb([1u8, 2, 1]);
    p.apply(|v| v * 3);
    println!("{:?} {:?} {:?}", p, most(&p), p.map(|v| v + 1));
    p.apply2(&Rgb([10, 20, 30]), |a, b| a + b);
    println!("{:?} {:?}", p, copied(&[p, Rgb([0, 0, 0])]));
    let l = [Luma([0.25f32]), Luma([0.5])];
    println!("{:?} {:?} {:?}", most(&l[1]), Luma::first(&l), copied(&l[1..]).channels());
}
