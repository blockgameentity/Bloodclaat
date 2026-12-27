// A constant with text of its own given to a map as a key and as a value, more than once; and a struct
// with drop work whose impl bounds its parameter by a trait with an associated type.
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::marker::PhantomData;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Oid { bytes: Cow<'static, [u8]> }

pub const COMMON: Oid = Oid { bytes: Cow::Borrowed(&[85, 4, 3]) };
pub const COUNTRY: Oid = Oid { bytes: Cow::Borrowed(&[85, 4, 6]) };

pub trait Sized2 { type Size: Clone; const LEN: usize; fn log(text: &str) -> usize; }
pub struct Short;
impl Sized2 for Short { type Size = u8; const LEN: usize = 2; fn log(text: &str) -> usize { text.len() } }

pub struct Output<T: Sized2> { bytes: Vec<u8>, made: PhantomData<T> }
impl<T: Sized2> Drop for Output<T> {
    fn drop(&mut self) { self.bytes.clear(); println!("cleared {}", T::log("ab")); }
}

fn main() {
    let mut names = HashMap::new();
    names.insert(COMMON, "CN");
    names.insert(COUNTRY, "C");
    let mut back = BTreeMap::new();
    back.insert("CN", COMMON);
    back.insert("C", COUNTRY);
    back.insert("X", COMMON);
    println!("{:?} {:?} {:?}", names.get(&COMMON), names.get(&back["C"]), back);
    let kept = Output::<Short> { bytes: vec![1, 2], made: PhantomData };
    println!("{} {}", kept.bytes.len(), Short::LEN);
}
