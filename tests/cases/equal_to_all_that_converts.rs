//! A set of flags that compares with all that converts to it, itself included, and is asked by value
//! from a field, as flagset's `FlagSet`.
trait Flags: Copy {
    type Bits: Copy + PartialEq + std::fmt::Debug;
    fn bits(self) -> Self::Bits;
}

#[derive(Clone, Copy, Debug)]
struct FlagSet<F: Flags>(F::Bits);

impl<F: Flags, R: Copy + Into<FlagSet<F>>> PartialEq<R> for FlagSet<F> {
    fn eq(&self, rhs: &R) -> bool { self.0 == (*rhs).into().0 }
}

impl<F: Flags> Eq for FlagSet<F> {}

fn both<F: Flags>(a: FlagSet<F>, n: u32) -> String { format!("{:?}/{n}", a.0) }

impl<F: Flags> FlagSet<F> {
    fn of(f: F) -> Self { FlagSet(f.bits()) }
    fn same_as(self, f: F) -> bool { self == Self::of(f) }
    fn beside(self, n: impl Into<u32>) -> String { both(self, n.into()) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key { Sign, Agree }

impl Flags for Key {
    type Bits = u16;
    fn bits(self) -> u16 { match self { Key::Sign => 1, Key::Agree => 16 } }
}

impl From<Key> for u32 {
    fn from(k: Key) -> u32 { k.bits() as u32 + 100 }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Usage(FlagSet<Key>);

impl Usage {
    fn sign(&self) -> String { self.0.beside(Key::Sign) }
    fn agree(&self) -> String { self.0.beside(Key::Agree) }
}

pub fn run() -> String {
    let a = Usage(FlagSet::of(Key::Agree));
    let b = Usage(FlagSet::of(Key::Sign));
    format!("{} {} {} {} {} {} {}", a == a.clone(), a == b, a != b, a.0.same_as(Key::Agree), b.0.same_as(Key::Agree), a.sign(), b.agree())
}
