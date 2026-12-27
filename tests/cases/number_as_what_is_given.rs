// A trait of numbers bounded on a known type, `where f32: As<T>`: which impl a call takes, the types given say.
// moxcms makes its tables so with num_traits' `AsPrimitive`.
trait As<T: Copy>: Copy {
    fn as_(self) -> T;
}

macro_rules! all_as {
    ($from:ty => $($to:ty),*) => { $(impl As<$to> for $from {
        fn as_(self) -> $to {
            self as $to
        }
    })* };
}

all_as!(f32 => u8, u16, f32);
all_as!(u32 => u8, u16, f32);

trait Sized2 {
    const FINITE: bool;
}

impl Sized2 for u8 {
    const FINITE: bool = true;
}
impl Sized2 for u16 {
    const FINITE: bool = true;
}
impl Sized2 for f32 {
    const FINITE: bool = false;
}

fn table<T: Copy + Default + Sized2, const N: usize>(bits: u32) -> [T; N]
where
    f32: As<T>,
{
    let mut table = [T::default(); N];
    let max = ((1u32 << bits) - 1) as f32;
    for (n, v) in table.iter_mut().enumerate() {
        let x = n as f32 / (N - 1) as f32;
        *v = if T::FINITE { (x * max).round().as_() } else { x.as_() };
    }
    table
}

struct Expand<T> {
    bits: u32,
    seen: Vec<T>,
}

trait Run<T> {
    fn run(&mut self, src: &[T], dst: &mut [T]);
}

impl<T: Copy + Default + Sized2> Run<T> for Expand<T>
where
    u32: As<T>,
{
    fn run(&mut self, src: &[T], dst: &mut [T]) {
        let max: T = ((1u32 << self.bits) - 1).as_();
        for (s, d) in src.iter().zip(dst.chunks_exact_mut(2)) {
            d[0] = *s;
            d[1] = max;
            self.seen.push(*s);
        }
    }
}

fn both<T: Copy + Default + Sized2>(bits: u32) -> (Vec<T>, usize)
where
    f32: As<T>,
    u32: As<T>,
{
    let from = table::<T, 5>(bits);
    let mut out = vec![T::default(); 10];
    let mut expand = Expand { bits, seen: Vec::new() };
    expand.run(&from, &mut out);
    (out, expand.seen.len())
}

fn main() {
    println!("{:?}", both::<u8>(8));
    println!("{:?}", both::<u16>(10));
    println!("{:?}", both::<f32>(1));
    println!("{:?}", table::<u8, 3>(4));
}
