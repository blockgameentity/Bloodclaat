//! A crate with one trait for `char` and `u32`, whose generic functions another crate calls with either.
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

pub fn width<T: Packed>() -> usize { T::width() }
pub fn width_through<T: Packed>() -> usize { width::<T>() + 10 }
pub fn named<T: Packed>(_: T) -> String { format!("{}{}", T::name(), width_through::<T>()) }
pub fn turned<T: Packed>(x: T) -> T { T::unpack(x.pack()) }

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
pub struct Trie<T: Packed> { pub data: List<T>, pub fallback: T }

impl<T: Packed> Trie<T> {
    pub fn get(&self, i: usize) -> T { self.data.get(i).unwrap_or(self.fallback) }
}

