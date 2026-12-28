// A constructor lends a static that a function makes in the struct it answers, as icu's `...Borrowed` types lend their compiled data.
use std::marker::PhantomData;

#[derive(Debug, PartialEq)]
struct Ends<'a> { bytes: &'a [u8], fallback: u8 }
impl<'a> Ends<'a> { const fn from_parts(bytes: &'a [u8], fallback: u8) -> Self { Ends { bytes, fallback } } }

trait Property: Sized + 'static { const SINGLETON: &'static Ends<'static>; }
struct Letter;
struct Digit;
struct Baked;
impl Baked {
    const LETTERS: &'static Ends<'static> = &Ends::from_parts(b"\x05\x8f\xe9", 3);
    const DIGITS: &'static Ends<'static> = &Ends::from_parts(b"09", 7);
    const NONE: &'static Ends<'static> = &Ends::from_parts(&[], 9);
}
impl Property for Letter { const SINGLETON: &'static Ends<'static> = Baked::LETTERS; }
impl Property for Digit { const SINGLETON: &'static Ends<'static> = Baked::DIGITS; }

struct Map<T> { ends: Ends<'static>, of: PhantomData<T> }
impl<T> Map<T> { fn as_borrowed(&self) -> Borrowed<'_, T> { Borrowed { map: &self.ends, of: PhantomData } } }

#[derive(Clone, Copy)]
struct Borrowed<'a, T> { map: &'a Ends<'a>, of: PhantomData<T> }
impl<T: Property> Borrowed<'static, T> {
    fn new() -> Self { Borrowed { map: T::SINGLETON, of: PhantomData } }
}
impl<T> Borrowed<'_, T> {
    fn find(&self, of: u8) -> u8 { self.map.bytes.iter().position(|&end| of < end).map(|n| n as u8).unwrap_or(self.map.fallback) }
}

fn main() {
    let letters = Borrowed::<Letter>::new();
    println!("{} {} {}", letters.find(1), letters.find(0x80), letters.find(0xf0));
    let digits = Borrowed::<Digit>::new();
    println!("{} {}", digits.find(b'1'), digits.find(b'z'));
    println!("{:?} {}", Baked::NONE, Baked::NONE.bytes.len());
    let own = Map::<Digit> { ends: Ends::from_parts(b"\xff", 1), of: PhantomData };
    println!("{} {}", own.as_borrowed().find(254), own.as_borrowed().find(255));
    println!("{}", own.ends == *Digit::SINGLETON);
}
