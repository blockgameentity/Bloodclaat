// A struct made of another one that keeps what it is lent, as base64's `Base64Display`, and one made of what a method lends,
// as icu's `Char16Trie::iter`.
use std::fmt;
use std::ops::Deref;
trait Engine { fn digit(&self, n: u8) -> char; }
#[derive(Clone)]
struct Letters { first: u8 }
impl Engine for Letters { fn digit(&self, n: u8) -> char { (self.first + n) as char } }
struct Encoder<'e, E: Engine> { engine: &'e E }
impl<'e, E: Engine> Encoder<'e, E> { fn new(engine: &'e E) -> Self { Encoder { engine } } }
struct Shown<'a, 'e, E: Engine> { bytes: &'a [u8], encoder: Encoder<'e, E> }
impl<'a, 'e, E: Engine> Shown<'a, 'e, E> { fn new(bytes: &'a [u8], engine: &'e E) -> Self { Shown { bytes, encoder: Encoder::new(engine) } } }
impl<E: Engine> fmt::Display for Shown<'_, '_, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for b in self.bytes { write!(f, "{}", self.encoder.engine.digit(*b))?; }
        Ok(())
    }
}

struct Units { all: Vec<u16> }
struct Held { units: Units }
impl Deref for Held { type Target = Units; fn deref(&self) -> &Units { &self.units } }
struct Trie { data: Held }
struct Walk<'a> { trie: &'a Units, at: Option<usize> }
impl<'a> Walk<'a> {
    fn new(trie: &'a Units) -> Self { Walk { trie, at: Some(0) } }
    fn step(&mut self) -> Option<u16> { let at = self.at?; self.at = if at + 1 < self.trie.all.len() { Some(at + 1) } else { None }; self.trie.all.get(at).copied() }
}
impl Trie { fn iter(&self) -> Walk<'_> { Walk::new(self.data.deref()) } }

fn main() {
    let upper = Letters { first: b'A' };
    println!("{}", Shown::new(&[0, 2, 1], &upper));
    println!("{}", Shown::new(&[], &Letters { first: b'a' }));
    let trie = Trie { data: Held { units: Units { all: vec![7, 8] } } };
    let mut walk = trie.iter();
    println!("{:?} {:?} {:?}", walk.step(), walk.step(), walk.step());
}
