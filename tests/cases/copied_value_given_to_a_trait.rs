// A trait turns a type into another that it asks to be `Copy`, and back, both by value: for a pair, for an `Option`, and for the
// items of a lent slice, as zerovec's `AsULE` does. One changes what it is given, which its caller must not see.
trait Raw: Copy + std::fmt::Debug { fn weight(&self) -> u32; }
trait AsRaw: Copy { type Raw: Raw; fn to_raw(self) -> Self::Raw; fn from_raw(raw: Self::Raw) -> Self; }

#[derive(Clone, Copy, Debug)]
struct Two([u8; 2]);
impl Raw for Two { fn weight(&self) -> u32 { self.0[0] as u32 + self.0[1] as u32 } }
impl Raw for u8 { fn weight(&self) -> u32 { *self as u32 } }
impl AsRaw for u16 { type Raw = Two; fn to_raw(self) -> Two { Two(self.to_le_bytes()) } fn from_raw(mut raw: Two) -> u16 { raw.0.swap(0, 1); u16::from_be_bytes(raw.0) } }
impl AsRaw for u8 { type Raw = u8; fn to_raw(self) -> u8 { self } fn from_raw(raw: u8) -> u8 { raw } }

#[derive(Clone, Copy, Debug)]
struct Pair<A, B>(A, B);
impl<A: Raw, B: Raw> Raw for Pair<A, B> { fn weight(&self) -> u32 { self.0.weight() + self.1.weight() } }
impl<A: AsRaw, B: AsRaw> AsRaw for (A, B) {
    type Raw = Pair<A::Raw, B::Raw>;
    fn to_raw(self) -> Self::Raw { Pair(self.0.to_raw(), self.1.to_raw()) }
    fn from_raw(raw: Self::Raw) -> Self { (A::from_raw(raw.0), B::from_raw(raw.1)) }
}

#[derive(Clone, Copy, Debug)]
struct Maybe<U> { held: Option<U> }
impl<U: Copy> Maybe<U> { fn get(self) -> Option<U> { self.held } }
impl<U: Raw> Raw for Maybe<U> { fn weight(&self) -> u32 { match &self.held { Some(u) => 1 + u.weight(), None => 0 } } }
impl<T: AsRaw> AsRaw for Option<T> {
    type Raw = Maybe<T::Raw>;
    fn to_raw(self) -> Self::Raw { Maybe { held: self.map(T::to_raw) } }
    fn from_raw(raw: Self::Raw) -> Self { raw.get().map(T::from_raw) }
}

fn at<T: AsRaw>(all: &[T::Raw], i: usize) -> Option<T> { all.get(i).copied().map(T::from_raw) }
struct Items<'a, T: AsRaw>(std::slice::Iter<'a, T::Raw>);
impl<'a, T: AsRaw> Iterator for Items<'a, T> { type Item = T; fn next(&mut self) -> Option<T> { self.0.next().copied().map(T::from_raw) } }

fn main() {
    let raw = (513u16, 7u8).to_raw();
    println!("{:?} {} {:?}", raw, raw.weight(), <(u16, u8)>::from_raw(raw));
    let some = Some(258u16).to_raw();
    let none = None::<u16>.to_raw();
    println!("{:?} {} {} {:?}", some, some.weight(), none.weight(), Option::<u16>::from_raw(some));
    let list = [1u16.to_raw(), 256u16.to_raw(), 770u16.to_raw()];
    println!("{:?} {:?}", at::<u16>(&list, 2), at::<u16>(&list, 3));
    println!("{:?}", Items::<u16>(list.iter()).collect::<Vec<u16>>());
    println!("{:?} {:?}", list, raw);
}
