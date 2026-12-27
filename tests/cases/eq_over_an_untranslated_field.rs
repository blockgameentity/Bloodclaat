//@ gap: RawNiched
// A derived `==` of a struct whose field is over a generic union, as icu_properties'
// `PropertyScriptToIcuScriptMap` over zerovec's `NichedOptionULE`: the comparison is a gap too.
trait Stored: Copy {
    type Raw: Copy + PartialEq;
    fn to_raw(self) -> Self::Raw;
}

#[derive(Clone, Copy)]
union RawNiched<U: Copy> {
    none: u32,
    some: U,
}

impl<U: Copy> PartialEq for RawNiched<U> {
    fn eq(&self, other: &Self) -> bool {
        unsafe { self.none == other.none }
    }
}

#[derive(Clone, Copy)]
struct Niched<U>(Option<U>);

impl Stored for Niched<u32> {
    type Raw = RawNiched<u32>;
    fn to_raw(self) -> Self::Raw {
        match self.0 {
            Some(some) => RawNiched { some },
            None => RawNiched { none: 0 },
        }
    }
}

struct Items<T: Stored> {
    raw: Vec<T::Raw>,
}

impl<T: Stored> PartialEq for Items<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

#[derive(PartialEq)]
struct Map {
    items: Items<Niched<u32>>,
}

fn main() {
    let map = Map { items: Items { raw: vec![Niched(Some(3)).to_raw()] } };
    println!("{}", map == map);
}
