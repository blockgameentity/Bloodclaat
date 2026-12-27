// What a trait binds for a number, named in the head of another block, as `type ULE = <u16 as AsULE>::ULE` of
// icu_properties' scripts.
trait Kept: Copy + PartialEq {
    type Raw: Copy + PartialEq;
    fn to_raw(self) -> Self::Raw;
    fn from_raw(raw: Self::Raw) -> Self;
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Bytes([u8; 2]);

impl Kept for u16 {
    type Raw = Bytes;
    fn to_raw(self) -> Bytes {
        Bytes(self.to_le_bytes())
    }
    fn from_raw(raw: Bytes) -> u16 {
        u16::from_le_bytes(raw.0)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Script(u16);

impl Kept for Script {
    type Raw = <u16 as Kept>::Raw;
    fn to_raw(self) -> Self::Raw {
        self.0.to_raw()
    }
    fn from_raw(raw: Self::Raw) -> Self {
        Script(Kept::from_raw(raw))
    }
}

struct List<T: Kept> {
    raw: Vec<T::Raw>,
}

impl<T: Kept> List<T> {
    fn of(items: &[T]) -> Self {
        List { raw: items.iter().map(|x| x.to_raw()).collect() }
    }
    fn get(&self, at: usize) -> Option<T> {
        self.raw.get(at).map(|r| T::from_raw(*r))
    }
}

impl<T: Kept> PartialEq for List<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

#[derive(PartialEq)]
struct Scripts {
    values: List<Script>,
}

fn first(raw: <u16 as Kept>::Raw) -> u8 {
    raw.0[0]
}

fn main() {
    let a = Scripts { values: List::of(&[Script(1), Script(515)]) };
    let b = Scripts { values: List::of(&[Script(1), Script(516)]) };
    println!("{} {}", a == b, a == Scripts { values: List::of(&[Script(1), Script(515)]) });
    println!("{:?} {:?} {}", a.values.get(1), b.values.get(2), first(515u16.to_raw()));
}
