// A number that a generic `get(&self) -> &T` lends, answered in turn by what is written per number type, as deranged's
// `RangedI8::get_ref` of its `Unsafe<i8>`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Unsafe<T>(T);
impl<T> Unsafe<T> {
    const fn get(&self) -> &T { &self.0 }
}

macro_rules! ranged {
    ($($name:ident: $internal:ty),*) => { $(
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        struct $name<const MIN: $internal, const MAX: $internal>(Unsafe<$internal>);
        impl<const MIN: $internal, const MAX: $internal> $name<MIN, MAX> {
            fn new(value: $internal) -> Option<Self> { if value < MIN || value > MAX { None } else { Some(Self(Unsafe(value))) } }
            fn get_ref(&self) -> &$internal {
                let value = self.0.get();
                assert!(MIN <= *value && *value <= MAX);
                value
            }
            fn get(self) -> $internal {
                assert!(MIN <= *self.0.get());
                *self.0.get()
            }
            fn twice(&self) -> $internal {
                let r = self.0.get();
                let kept = [r, r];
                *kept[0] + *kept[1]
            }
        }
    )* };
}
ranged!(RangedI8: i8, RangedI64: i64, RangedI128: i128, RangedU32: u32);

fn larger<'a, T: PartialOrd>(a: &'a Unsafe<T>, b: &'a Unsafe<T>) -> &'a T { if a.get() > b.get() { a.get() } else { b.get() } }

fn main() {
    let a = RangedI8::<-25, 25>::new(-7).unwrap();
    let b = RangedI64::<0, 99>::new(98).unwrap();
    let c = RangedI128::<-5, 5>::new(4).unwrap();
    let d = RangedU32::<0, 1>::new(1).unwrap();
    println!("{} {} {} {}", a.get_ref(), b.get_ref(), c.get_ref(), d.get_ref());
    println!("{} {} {} {}", a.get(), b.get() + 1, c.get(), d.twice());
    println!("{:?} {}", RangedI8::<0, 1>::new(2), larger(&Unsafe(3u8), &Unsafe(4)));
    let n: i8 = *a.get_ref() + 1;
    println!("{n} {}", *larger(&a.0, &Unsafe(n)));
}
