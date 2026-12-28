// A trait's method that takes its value is called with a copy of a lent one: each part of a tuple, the value of an
// `Option`, an item of a list, as zerovec turns numbers into bytes and back.
trait AsBytes: Copy {
    type Bytes: Copy;
    fn to_bytes(self) -> Self::Bytes;
    fn from_bytes(bytes: Self::Bytes) -> Self;
}
impl AsBytes for u16 {
    type Bytes = [u8; 2];
    fn to_bytes(self) -> [u8; 2] { self.to_le_bytes() }
    fn from_bytes(bytes: [u8; 2]) -> Self { u16::from_le_bytes(bytes) }
}
impl AsBytes for u8 {
    type Bytes = u8;
    fn to_bytes(self) -> u8 { self }
    fn from_bytes(bytes: u8) -> Self { bytes }
}
#[derive(Clone, Copy)]
struct Two<A, B>(A, B);
impl<A: AsBytes, B: AsBytes> AsBytes for (A, B) {
    type Bytes = Two<A::Bytes, B::Bytes>;
    fn to_bytes(self) -> Self::Bytes { Two(self.0.to_bytes(), self.1.to_bytes()) }
    fn from_bytes(bytes: Self::Bytes) -> Self { (A::from_bytes(bytes.0), B::from_bytes(bytes.1)) }
}
#[derive(Clone, Copy)]
struct Maybe<U>(Option<U>);
impl<T: AsBytes> AsBytes for Option<T> {
    type Bytes = Maybe<T::Bytes>;
    fn to_bytes(self) -> Self::Bytes { Maybe(self.map(T::to_bytes)) }
    fn from_bytes(bytes: Self::Bytes) -> Self { bytes.0.map(T::from_bytes) }
}
struct Packed<T: AsBytes> { items: Vec<T::Bytes> }
struct Items<'a, T: AsBytes> { rest: std::slice::Iter<'a, T::Bytes> }
impl<T: AsBytes> Packed<T> {
    fn get(&self, at: usize) -> Option<T> { self.items.get(at).copied().map(T::from_bytes) }
    fn iter(&self) -> Items<'_, T> { Items { rest: self.items.iter() } }
}
impl<T: AsBytes> Iterator for Items<'_, T> {
    type Item = T;
    fn next(&mut self) -> Option<T> { self.rest.next().copied().map(T::from_bytes) }
}
impl<T: AsBytes> DoubleEndedIterator for Items<'_, T> {
    fn next_back(&mut self) -> Option<T> { self.rest.next_back().copied().map(T::from_bytes) }
}

fn main() {
    let two = (513u16, 7u8).to_bytes();
    println!("{:?} {} {:?}", two.0, two.1, <(u16, u8)>::from_bytes(two));
    println!("{:?} {:?}", Some(258u16).to_bytes().0, Option::<u8>::from_bytes(None::<u8>.to_bytes()));
    let packed = Packed::<u16> { items: [1u16, 500, 60000].iter().map(|n| n.to_bytes()).collect() };
    println!("{:?} {:?}", packed.get(1), packed.get(3));
    let mut items = packed.iter();
    println!("{:?} {:?} {:?} {:?}", items.next(), items.next_back(), items.next(), items.next());
}
