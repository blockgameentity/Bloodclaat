// A derived `PartialEq` of a generic struct and enum over a generic `eq` written by hand, as icu_collections's
// `CodePointTrie` over `ZeroVec` and icu_properties's `PropertyCodePointMap` over that.
trait Unaligned: Copy {
    type Raw: Copy;
    fn raw(self) -> Self::Raw;
    fn byte(r: Self::Raw) -> u8;
}

impl Unaligned for u16 {
    type Raw = [u8; 2];
    fn raw(self) -> [u8; 2] {
        self.to_le_bytes()
    }
    fn byte(r: [u8; 2]) -> u8 {
        r[0]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Script(u8);

impl Unaligned for Script {
    type Raw = u8;
    fn raw(self) -> u8 {
        self.0
    }
    fn byte(r: u8) -> u8 {
        r
    }
}

struct Packed<T: Unaligned> {
    raw: Vec<T::Raw>,
}

impl<T: Unaligned> Packed<T> {
    fn of(items: &[T]) -> Self {
        Packed { raw: items.iter().map(|i| i.raw()).collect() }
    }
    fn bytes(&self) -> Vec<u8> {
        self.raw.iter().map(|r| T::byte(*r)).collect()
    }
}

impl<T: Unaligned> PartialEq for Packed<T> {
    fn eq(&self, other: &Self) -> bool {
        self.bytes() == other.bytes()
    }
}

#[derive(PartialEq)]
struct Trie<T: Unaligned> {
    height: u32,
    index: Packed<u16>,
    data: Packed<T>,
    error: T,
}

#[derive(PartialEq)]
enum Map<T: Unaligned> {
    Trie(Trie<T>),
    Empty,
}

#[derive(PartialEq)]
struct Scripts {
    trie: Trie<Script>,
    name: String,
}

fn trie(height: u32, data: &[u8]) -> Trie<Script> {
    let data: Vec<Script> = data.iter().map(|d| Script(*d)).collect();
    Trie { height, index: Packed::of(&[1, 2]), data: Packed::of(&data), error: Script(0) }
}

fn main() {
    println!("{} {}", trie(1, &[1, 2]) == trie(1, &[1, 2]), trie(1, &[1, 2]) == trie(1, &[1, 3]));
    println!("{}", trie(1, &[1]) == trie(2, &[1]));
    println!("{} {}", Map::Trie(trie(1, &[4])) == Map::Trie(trie(1, &[4])), Map::Trie(trie(1, &[4])) == Map::Empty);
    let a = Scripts { trie: trie(1, &[9]), name: "a".into() };
    let b = Scripts { trie: trie(1, &[9]), name: "a".into() };
    println!("{}", a == b);
}
