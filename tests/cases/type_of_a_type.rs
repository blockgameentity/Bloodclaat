// A struct over an iterator that keeps a type of its item's type, and the iterator in a `Fuse`, as
// serde's `MapDeserializer` does.
use std::iter::Fuse;

trait Pair {
    type First;
    type Second;
    fn split(self) -> (Self::First, Self::Second);
}

impl<A, B> Pair for (A, B) {
    type First = A;
    type Second = B;
    fn split(self) -> (A, B) {
        self
    }
}

struct Entries<I>
where
    I: Iterator,
    I::Item: Pair,
{
    iter: Fuse<I>,
    value: Option<<I::Item as Pair>::Second>,
    count: usize,
}

impl<I> Entries<I>
where
    I: Iterator,
    I::Item: Pair,
{
    fn new(iter: I) -> Self {
        Entries { iter: iter.fuse(), value: None, count: 0 }
    }

    fn next_key(&mut self) -> Option<<I::Item as Pair>::First> {
        match self.iter.next() {
            Some(item) => {
                let (key, value) = item.split();
                self.value = Some(value);
                self.count += 1;
                Some(key)
            }
            None => None,
        }
    }

    fn next_value(&mut self) -> <I::Item as Pair>::Second {
        self.value.take().expect("a value follows its key")
    }

    fn left(self) -> usize {
        self.iter.count()
    }
}

struct Words {
    at: u32,
}

impl Iterator for Words {
    type Item = (String, u32);
    // Gives nothing at 3, and would go on after it: the `Fuse` must not ask again.
    fn next(&mut self) -> Option<(String, u32)> {
        self.at += 1;
        if self.at == 3 { None } else { Some((format!("w{}", self.at), self.at * 10)) }
    }
}

struct Lengths {
    left: Vec<&'static str>,
}

impl Iterator for Lengths {
    type Item = (usize, bool);
    fn next(&mut self) -> Option<(usize, bool)> {
        let word = self.left.pop()?;
        Some((word.len(), word.starts_with('a')))
    }
}

fn main() {
    let mut words = Entries::new(Words { at: 0 });
    while let Some(key) = words.next_key() {
        println!("{key} = {}", words.next_value());
    }
    println!("again: {:?}, {} read", words.next_key(), words.count);

    let mut lengths = Entries::new(Lengths { left: vec!["apple", "fig", "avocado", "plum"] });
    let first = lengths.next_key();
    println!("{first:?} {}", lengths.next_value());
    if let Some(n) = lengths.next_key() {
        println!("{n} {}", lengths.next_value());
    }
    println!("{} left", lengths.left());
}
