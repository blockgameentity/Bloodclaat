// A derived `Debug` whose field is shown by an impl that asks more of the parameter than the derive does, which the
// struct's own bound gives, as icu's `CodePointTrie` over a `ZeroVec`.
use std::fmt;
use std::marker::PhantomData;

trait AsRaw: Copy {
    type Raw: Copy + fmt::Debug;
    fn from_raw(raw: Self::Raw) -> Self;
}
#[derive(Clone, Copy, Debug)]
struct Raw2([u8; 2]);
#[derive(Clone, Copy, Debug)]
struct Raw4([u8; 4]);
impl AsRaw for u16 {
    type Raw = Raw2;
    fn from_raw(raw: Raw2) -> u16 { u16::from_le_bytes(raw.0) }
}
impl AsRaw for u32 {
    type Raw = Raw4;
    fn from_raw(raw: Raw4) -> u32 { u32::from_le_bytes(raw.0) }
}

#[derive(Clone)]
struct Packed<T: AsRaw> {
    raw: Vec<T::Raw>,
    of: PhantomData<T>,
}

impl<T: AsRaw> Packed<T> {
    fn new(raw: Vec<T::Raw>) -> Self { Packed { raw, of: PhantomData } }
    fn all(&self) -> Vec<T> { self.raw.iter().map(|r| T::from_raw(*r)).collect() }
}

impl<T: AsRaw + fmt::Debug> fmt::Debug for Packed<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Packed([")?;
        for one in self.all() { write!(f, "{one:?};")?; }
        write!(f, "])")
    }
}

trait TrieValue: Copy + Eq + AsRaw {
    type Error: fmt::Display;
    fn narrow(wide: u32) -> Result<Self, Self::Error>;
    fn wide(self) -> u32;
}
impl TrieValue for u32 {
    type Error = String;
    fn narrow(wide: u32) -> Result<u32, String> { if wide > 9 { Err(format!("{wide} is too large")) } else { Ok(wide) } }
    fn wide(self) -> u32 { self }
}

#[derive(Debug)]
struct Trie<T: TrieValue> {
    index: Packed<u16>,
    data: Packed<T>,
    error_value: T,
}

fn main() {
    let trie = Trie { index: Packed::new(vec![Raw2([1, 0]), Raw2([2, 1])]), data: Packed::<u32>::new(vec![Raw4([9, 0, 0, 0])]), error_value: 3 };
    println!("{trie:?} {}", trie.error_value.wide());
    println!("{:?} {:?}", <u32 as TrieValue>::narrow(4), <u32 as TrieValue>::narrow(12));
}
