// A function whose bound says what an associated type is, `Pixel = P`, copied for a pixel: what that pixel's own
// type is follows from it. And a small pixel that a getter lends, copied out of it.
trait Num: Copy + PartialOrd + std::fmt::Debug {
    const MAX: Self;
    fn to_f(self) -> f32;
    fn from_f(v: f32) -> Self;
}

impl Num for u8 {
    const MAX: u8 = 255;
    fn to_f(self) -> f32 { self as f32 }
    fn from_f(v: f32) -> u8 { v as u8 }
}

impl Num for f32 {
    const MAX: f32 = 1.0;
    fn to_f(self) -> f32 { self }
    fn from_f(v: f32) -> f32 { v }
}

trait Dot: Copy {
    type Sub: Num;
    fn each<F: FnMut(Self::Sub) -> Self::Sub>(&self, f: F) -> Self;
    fn first(&self) -> Self::Sub;
}

#[derive(Clone, Copy, Debug)]
struct Two<T>([T; 2]);

#[derive(Clone, Copy, Debug)]
struct One<T>([T; 1]);

impl<T: Num> Dot for Two<T> {
    type Sub = T;
    fn each<F: FnMut(T) -> T>(&self, mut f: F) -> Two<T> { Two([f(self.0[0]), f(self.0[1])]) }
    fn first(&self) -> T { self.0[0] }
}

impl<T: Num> Dot for One<T> {
    type Sub = T;
    fn each<F: FnMut(T) -> T>(&self, mut f: F) -> One<T> { One([f(self.0[0])]) }
    fn first(&self) -> T { self.0[0] }
}

trait View {
    type Pixel: Dot;
    fn width(&self) -> u32;
    fn at(&self, x: u32) -> Self::Pixel;
    fn first_of(&self, x: u32) -> <Self::Pixel as Dot>::Sub { self.at(x).first() }
    fn dots(&self) -> Dots<'_, Self> where Self: Sized { Dots { image: self, x: 0 } }
}

struct Dots<'a, I: ?Sized> {
    image: &'a I,
    x: u32,
}

impl<I: View + ?Sized> Iterator for Dots<'_, I> {
    type Item = (u32, I::Pixel);
    fn next(&mut self) -> Option<(u32, I::Pixel)> {
        if self.x >= self.image.width() { return None; }
        self.x += 1;
        Some((self.x - 1, self.image.at(self.x - 1)))
    }
}

struct Buffer<P> {
    data: Vec<P>,
}

impl<P: Dot> Buffer<P> {
    fn get(&self, x: u32) -> &P { &self.data[x as usize] }
}

impl<P: Dot> View for Buffer<P> {
    type Pixel = P;
    fn width(&self) -> u32 { self.data.len() as u32 }
    fn at(&self, x: u32) -> P { *self.get(x) }
}

fn brighten<I, P, S>(image: &I, by: f32) -> Buffer<P>
where
    I: View<Pixel = P>,
    P: Dot<Sub = S>,
    S: Num,
{
    let max = S::MAX.to_f();
    let mut out = Vec::new();
    for (_, dot) in image.dots() {
        out.push(dot.each(|v| S::from_f((v.to_f() + by).min(max))));
    }
    Buffer { data: out }
}

fn main() {
    let a = Buffer { data: vec![Two([1u8, 250]), Two([3, 4])] };
    println!("{:?} {:?}", brighten(&a, 10.0).data, a.first_of(1));
    let b = Buffer { data: vec![One([0.25f32]), One([0.75])] };
    println!("{:?} {:?}", brighten(&b, 0.5).data, b.first_of(0));
}
