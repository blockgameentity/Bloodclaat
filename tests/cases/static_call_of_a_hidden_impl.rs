//! A trait's function called on a generic type over `u32`, whose block asks a bound that has an impl for `char` too, as
//! `ZeroFrom` derived for icu_normalizer's tables over a `CodePointTrie<u32>`.
trait AsUle: Copy { type Ule: Copy; fn to(self) -> Self::Ule; }
impl AsUle for char { type Ule = [u8; 3]; fn to(self) -> [u8; 3] { let b = (self as u32).to_le_bytes(); [b[0], b[1], b[2]] } }
impl AsUle for u32 { type Ule = [u8; 4]; fn to(self) -> [u8; 4] { self.to_le_bytes() } }
trait Again { fn again(from: &Self) -> Self; }
struct Trie<T: AsUle> { data: Vec<T::Ule>, error: T }
impl<T: AsUle> Again for Trie<T> { fn again(from: &Self) -> Self { Trie { data: from.data.clone(), error: from.error } } }
struct Data { trie: Trie<u32>, cap: u8 }
impl Again for Data { fn again(from: &Self) -> Self { Data { trie: Trie::again(&from.trie), cap: from.cap } } }

fn main() {
    let made = Data { trie: Trie { data: vec![7u32.to()], error: 1 }, cap: 3 };
    let again = Data::again(&made);
    println!("{} {} {}", again.trie.data.len(), again.trie.error, again.cap);
    println!("{}", 'a'.to().len());
}
