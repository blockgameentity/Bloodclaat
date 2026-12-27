// A trait over `T` whose methods answer a struct that keeps an associated type of `T`, which a
// supertrait of `T`'s bound declares.
trait Stored: Copy {
    type Kept: Copy;
    fn keep(self) -> Self::Kept;
    fn back(kept: Self::Kept) -> Self;
}

trait Value: Stored + PartialEq {
    fn wide(self) -> u32;
}

impl Stored for u16 {
    type Kept = [u8; 2];
    fn keep(self) -> [u8; 2] {
        self.to_be_bytes()
    }
    fn back(kept: [u8; 2]) -> u16 {
        u16::from_be_bytes(kept)
    }
}

impl Value for u16 {
    fn wide(self) -> u32 {
        self as u32
    }
}

impl Stored for u8 {
    type Kept = u8;
    fn keep(self) -> u8 {
        self ^ 0xff
    }
    fn back(kept: u8) -> u8 {
        kept ^ 0xff
    }
}

impl Value for u8 {
    fn wide(self) -> u32 {
        self as u32
    }
}

struct Trie<T: Value> {
    data: Vec<T::Kept>,
    missing: T,
}

impl<T: Value> Trie<T> {
    fn slow(&self, at: usize) -> T {
        match self.data.get(at % 8) {
            Some(kept) => T::back(*kept),
            None => self.missing,
        }
    }
}

trait Typed<T: Value> {
    const LIMIT: usize;
    fn quick(&self, at: usize) -> Option<T> {
        if at < Self::LIMIT {
            self.untyped().data.get(at).map(|kept| T::back(*kept))
        } else {
            None
        }
    }
    fn get(&self, at: usize) -> T {
        if let Some(found) = self.quick(at) {
            found
        } else {
            self.untyped().slow(at)
        }
    }
    fn untyped(&self) -> &Trie<T>;
    fn into_untyped(self) -> Trie<T>;
}

struct Fast<T: Value> {
    inner: Trie<T>,
}

struct Small<T: Value> {
    inner: Trie<T>,
}

impl<T: Value> Typed<T> for Fast<T> {
    const LIMIT: usize = 4;
    fn untyped(&self) -> &Trie<T> {
        &self.inner
    }
    fn into_untyped(self) -> Trie<T> {
        self.inner
    }
}

impl<T: Value> Typed<T> for Small<T> {
    const LIMIT: usize = 1;
    fn untyped(&self) -> &Trie<T> {
        &self.inner
    }
    fn into_untyped(self) -> Trie<T> {
        self.inner
    }
}

fn trie<T: Value>(values: &[T], missing: T) -> Trie<T> {
    Trie { data: values.iter().map(|v| v.keep()).collect(), missing }
}

fn main() {
    let fast = Fast { inner: trie(&[1u16, 2, 300, 4, 5], 9) };
    let small = Small { inner: trie(&[7u8, 8], 1) };
    println!("{:?} {:?} {:?}", fast.quick(2), fast.quick(4), small.quick(1));
    println!("{} {} {}", fast.get(4), fast.get(6), fast.get(10).wide());
    println!("{} {}", small.get(1), small.get(3).wide());
    println!("{:?} {}", fast.into_untyped().data, small.into_untyped().slow(8));
}
