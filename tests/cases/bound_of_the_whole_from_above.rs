// A bound on `Rgb<S>` by a trait that several of its types have: what the trait above it asks of `S`, by its one
// implementation, holds too.
trait Zero {
    fn zero() -> Self;
}

impl Zero for u8 {
    fn zero() -> u8 { 0 }
}

impl Zero for u16 {
    fn zero() -> u16 { 0 }
}

trait Primitive: Copy + Zero + PartialOrd {}

impl Primitive for u8 {}
impl Primitive for u16 {}

trait Pixel: Copy {
    type Sub: Primitive;
    const COUNT: usize;
    fn from_part(part: &[Self::Sub]) -> Self;
    fn least(&self) -> Self::Sub;
    fn is_at(&self, v: Self::Sub) -> bool;
}

trait Named: Pixel {
    const NAME: &'static str;
}

#[derive(Clone, Copy, Debug)]
struct Rgb<T>([T; 3]);

impl<T: Primitive> Pixel for Rgb<T> {
    type Sub = T;
    const COUNT: usize = 3;
    fn from_part(part: &[T]) -> Rgb<T> { Rgb([part[0], part[1], part[2]]) }
    fn least(&self) -> T {
        let mut out = self.0[0];
        for v in self.0 { if v < out { out = v; } }
        out
    }
    fn is_at(&self, v: T) -> bool { self.least() == v }
}

impl Named for Rgb<u8> {
    const NAME: &'static str = "rgb8";
}

impl Named for Rgb<u16> {
    const NAME: &'static str = "rgb16";
}

struct Image<P: Pixel> {
    data: Vec<P>,
    floor: P::Sub,
}

impl<P: Pixel> Image<P> {
    fn from_raw(raw: &[P::Sub]) -> Option<Image<P>> {
        if raw.len() % P::COUNT != 0 { return None; }
        Some(Image { data: raw.chunks(P::COUNT).map(|c| P::from_part(c)).collect(), floor: P::Sub::zero() })
    }
}

impl<S> Image<Rgb<S>>
where
    Rgb<S>: Named<Sub = S>,
{
    fn from_raw_bgr(raw: &[S]) -> Option<Image<Rgb<S>>> {
        let mut img = Image::<Rgb<S>>::from_raw(raw)?;
        for p in img.data.iter_mut() { p.0.reverse(); }
        Some(img)
    }
    fn above(&self) -> usize { self.data.len() }
}

fn main() {
    let a = Image::<Rgb<u8>>::from_raw_bgr(&[1, 2, 3, 0, 5, 6]).unwrap();
    println!("{:?} {} {}", a.data, a.above(), <Rgb<u8> as Named>::NAME);
    let b = Image::<Rgb<u16>>::from_raw_bgr(&[700, 800, 900]).unwrap();
    println!("{:?} {} {}", b.data, b.above(), <Rgb<u16> as Named>::NAME);
    println!("{}", Image::<Rgb<u16>>::from_raw_bgr(&[1, 2]).is_none());
}
