//@ gap: a generic call that would run a trait's impl for another type
//! `#[derive(PartialEq, Debug)]` of a struct with a field over `u32`, where the bound of the field's type has an impl
//! for `char` too, which is one type with `u32` in Blood: as icu_normalizer's DecompositionData over a CodePointTrie.
use std::fmt::Debug;

trait AsUle: Copy {
    type Ule: Copy + Debug + PartialEq;
    fn to(self) -> Self::Ule;
}

#[derive(Debug, PartialEq, Clone, Copy)]
struct Three(u8, u8, u8);

#[derive(Debug, PartialEq, Clone, Copy)]
struct Four([u8; 4]);

impl AsUle for char {
    type Ule = Three;
    fn to(self) -> Three {
        let b = (self as u32).to_le_bytes();
        Three(b[0], b[1], b[2])
    }
}

impl AsUle for u32 {
    type Ule = Four;
    fn to(self) -> Four {
        Four(self.to_le_bytes())
    }
}

#[derive(Debug, PartialEq, Clone)]
struct Trie<T: AsUle> {
    data: Vec<T::Ule>,
    error: T,
}

#[derive(Debug, PartialEq, Clone)]
struct Data {
    trie: Trie<u32>,
    cap: u16,
}

#[derive(Debug, PartialEq, Clone)]
struct Letters {
    trie: Trie<char>,
}

fn main() {
    let of = |n: u32| Data { trie: Trie { data: vec![n.to(), 7u32.to()], error: n }, cap: 3 };
    println!("{} {:?}", of(5) == of(5), of(6));
    let letters = Letters { trie: Trie { data: vec!['a'.to()], error: 'b' } };
    println!("{} {:?}", letters == letters.clone(), letters);
}
