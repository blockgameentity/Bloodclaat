// One trait for `char` and for `u32`, as zerovec's `AsULE`: a generic function given either runs its own impl.
use std::marker::PhantomData;

pub trait Packed: Copy {
    type Raw: Copy + PartialEq + std::fmt::Debug;
    fn pack(self) -> Self::Raw;
    fn unpack(raw: Self::Raw) -> Self;
    fn width() -> usize;
    fn name() -> &'static str { "plain" }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CharRaw([u8; 3]);
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct IntRaw([u8; 4]);

impl Packed for char {
    type Raw = CharRaw;
    fn pack(self) -> CharRaw { let b = (self as u32).to_le_bytes(); CharRaw([b[0], b[1], b[2]]) }
    fn unpack(raw: CharRaw) -> char { char::from_u32(u32::from_le_bytes([raw.0[0], raw.0[1], raw.0[2], 0])).unwrap_or('?') }
    fn width() -> usize { 3 }
    fn name() -> &'static str { "char" }
}
impl Packed for u32 {
    type Raw = IntRaw;
    fn pack(self) -> IntRaw { IntRaw(self.to_le_bytes()) }
    fn unpack(raw: IntRaw) -> u32 { u32::from_le_bytes(raw.0) }
    fn width() -> usize { 4 }
}

fn width<T: Packed>() -> usize { T::width() }
fn width_through<T: Packed>() -> usize { width::<T>() + 10 }
fn named<T: Packed>(_: T) -> String { format!("{}{}", T::name(), width_through::<T>()) }
fn turned<T: Packed>(x: T) -> T { T::unpack(x.pack()) }

/// A holder of the packed form alone, as `ZeroVec`.
pub struct List<T: Packed> { raws: Vec<T::Raw>, of: PhantomData<T> }

impl<T: Packed> List<T> {
    pub fn new(of: &[T]) -> Self { List { raws: of.iter().map(|x| x.pack()).collect(), of: PhantomData } }
    pub fn get(&self, i: usize) -> Option<T> { self.raws.get(i).map(|r| T::unpack(*r)) }
    pub fn bytes(&self) -> usize { self.raws.len() * width::<T>() }
}

impl<T: Packed> PartialEq for List<T> {
    fn eq(&self, other: &Self) -> bool { self.raws.len() * T::width() == other.raws.len() * T::width() && self.raws == other.raws }
}

/// One such list held by another generic type, as `CodePointTrie` holds a `ZeroVec`.
pub struct Trie<T: Packed> { data: List<T>, fallback: T }

impl<T: Packed> Trie<T> {
    pub fn get(&self, i: usize) -> T { self.data.get(i).unwrap_or(self.fallback) }
}

/// A trait of the program for each holder, as zerofrom's `ZeroFrom`.
pub trait Lent { fn lent(&self) -> Self; fn weight(&self) -> usize; }
impl<T: Packed> Lent for List<T> {
    fn lent(&self) -> Self { List { raws: self.raws.clone(), of: PhantomData } }
    fn weight(&self) -> usize { self.raws.len() * T::width() }
}
impl<T: Packed> Lent for Trie<T> {
    fn lent(&self) -> Self { Trie { data: self.data.lent(), fallback: self.fallback } }
    fn weight(&self) -> usize { self.data.weight() + 100 * width::<T>() }
}
fn weighed<X: Lent>(x: &X) -> usize { x.lent().weight() }

pub fn run() -> String {
    let by_name: [fn() -> usize; 4] = [width::<char>, width::<u32>, width_through::<char>, <u32 as Packed>::width];
    let turn: fn(u32) -> u32 = turned::<u32>;
    let turned_all: Vec<u32> = vec![1u32, 0xff000002].into_iter().map(turned).map(|x| turn(x)).collect();
    let widest = [5u32, 2].into_iter().fold(0, |n, x| n + x as usize * width::<u32>());
    let mut out = format!("{widest} {} {} {} {} ", width::<char>(), width::<u32>(), width_through::<char>(), width_through::<u32>());
    out += &format!("{} {} {} {:#x} ", named('a'), named(7u32), turned('é'), turned(0x01020304u32));
    let chars = List::new(&['a', '🙃']);
    let ints = List::new(&[1u32, 0xff000001, 3]);
    out += &format!("{} {} {:?} {:?} {:?} ", chars.bytes(), ints.bytes(), chars.get(1), ints.get(1), ints.get(9));
    out += &format!("{} {} ", ints == List::new(&[1u32, 0xff000001, 3]), chars == List::new(&['a', 'b']));
    let trie = Trie { data: ints, fallback: 0xfe000000 };
    let letters = Trie { data: chars, fallback: '-' };
    out += &format!("{} {} {:#x} {} ", weighed(&trie), weighed(&letters), trie.lent().get(1), letters.lent().get(1));
    format!("{out}{:?} {turned_all:?} {:#x} {:#x} {} {}", by_name.map(|f| f()), trie.get(1), trie.get(5), letters.get(0), letters.get(5))
}
