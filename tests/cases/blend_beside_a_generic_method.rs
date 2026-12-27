// A trait for generic pixels whose methods hand on to a second trait: for one pixel that one works with the constant and
// the numbers of its type, for the other it only copies.
trait Num: Copy + PartialOrd + PartialEq + std::fmt::Debug {
    const MAX: Self;
    fn to_f(&self) -> Option<f32>;
    fn cast<N: Num>(v: N) -> Option<Self>;
    fn is_zero(&self) -> bool;
}

impl Num for u8 {
    const MAX: u8 = 255;
    fn to_f(&self) -> Option<f32> { Some(*self as f32) }
    fn cast<N: Num>(v: N) -> Option<u8> { let v = v.to_f()?; if v < 256.0 { Some(v as u8) } else { None } }
    fn is_zero(&self) -> bool { *self == 0 }
}

impl Num for f32 {
    const MAX: f32 = 1.0;
    fn to_f(&self) -> Option<f32> { Some(*self) }
    fn cast<N: Num>(v: N) -> Option<f32> { v.to_f() }
    fn is_zero(&self) -> bool { *self == 0.0 }
}

trait Blend { fn blend(&mut self, other: &Self); }

trait Pixel: Copy {
    type Sub: Num;
    fn all(&self) -> &[Self::Sub];
    fn map<F: FnMut(Self::Sub) -> Self::Sub>(&self, f: F) -> Self;
    fn blend(&mut self, other: &Self);
}

#[derive(Clone, Copy, Debug)]
struct Grey<T>([T; 1]);
#[derive(Clone, Copy, Debug)]
struct GreyA<T>([T; 2]);

impl<T: Num> Blend for Grey<T> {
    fn blend(&mut self, other: &Grey<T>) { *self = *other; }
}

impl<T: Num> Blend for GreyA<T> {
    fn blend(&mut self, other: &GreyA<T>) {
        if other.0[1].is_zero() { return; }
        if other.0[1] == T::MAX { *self = *other; return; }
        let max = T::MAX.to_f().unwrap();
        let (bg, ba) = (self.0[0].to_f().unwrap() / max, self.0[1].to_f().unwrap() / max);
        let (fg, fa) = (other.0[0].to_f().unwrap() / max, other.0[1].to_f().unwrap() / max);
        let a = ba + fa - ba * fa;
        let l = (fg * fa + bg * ba * (1.0 - fa)) / a;
        *self = GreyA([T::cast(max * l).unwrap(), T::cast(max * a).unwrap()]);
    }
}

macro_rules! pixels { ($($name:ident)*) => { $(
    impl<T: Num> Pixel for $name<T> {
        type Sub = T;
        fn all(&self) -> &[T] { &self.0 }
        fn map<F: FnMut(T) -> T>(&self, mut f: F) -> $name<T> {
            let mut made = *self;
            for v in made.0.iter_mut() { *v = f(*v); }
            made
        }
        fn blend(&mut self, other: &$name<T>) { Blend::blend(self, other) }
    }
)* } }
pixels! { Grey GreyA }

fn over<P: Pixel>(under: &mut [P], top: &P) -> usize {
    for p in under.iter_mut() { p.blend(top); }
    under.iter().map(|p| p.all().len()).sum()
}

fn main() {
    let mut a = [GreyA([10u8, 255]), GreyA([200, 100])];
    let n = over(&mut a, &GreyA([100, 128]));
    println!("{n} {a:?}");
    let n = over(&mut a, &GreyA([7, 0]));
    println!("{n} {a:?}");
    println!("{a:?}");
    let mut b = [GreyA([0.5f32, 0.5])];
    let n = over(&mut b, &GreyA([1.0, 0.5]));
    println!("{n} {}", b[0].0[1]);
    println!("{b:?}");
    println!("{:?} {:?}", b[0].map(|v| v * 2.0), a[1].map(|v| v / 2));
    let mut c = [Grey([1u8]), Grey([2])];
    println!("{}", over(&mut c, &Grey([9])));
    println!("{c:?}");
}
