//! A trait method without `self` whose answer may hold a slice lent by what it is given, with the lifetime left out:
//! protobuf's `fn as_ref(value: &Self::Value) -> ReflectValueRef`. Its row says which parameter lends.
#[derive(Debug, Clone, Copy, PartialEq)]
enum ValueRef<'a> {
    Num(u32),
    Bytes(&'a [u8]),
}

trait Kind {
    type Value;
    fn lent(value: &Self::Value) -> ValueRef<'_>;
    fn part(&self, value: &Self::Value) -> ValueRef<'_>;
    fn known(value: Self::Value) -> ValueRef<'static>;
}

struct Number;
struct Bytes {
    own: Vec<u8>,
}

impl Kind for Number {
    type Value = u32;
    fn lent(value: &u32) -> ValueRef<'_> {
        ValueRef::Num(*value)
    }
    fn part(&self, value: &u32) -> ValueRef<'_> {
        ValueRef::Num(*value + 1)
    }
    fn known(value: u32) -> ValueRef<'static> {
        ValueRef::Num(value)
    }
}

impl Kind for Bytes {
    type Value = Vec<u8>;
    fn lent(value: &Vec<u8>) -> ValueRef<'_> {
        ValueRef::Bytes(value)
    }
    fn part(&self, value: &Vec<u8>) -> ValueRef<'_> {
        if value.is_empty() {
            ValueRef::Num(0)
        } else {
            ValueRef::Bytes(&self.own)
        }
    }
    fn known(value: Vec<u8>) -> ValueRef<'static> {
        ValueRef::Num(value.len() as u32)
    }
}

fn size<K: Kind>(value: &K::Value) -> usize {
    match K::lent(value) {
        ValueRef::Num(n) => n as usize,
        ValueRef::Bytes(b) => b.len() + b.iter().filter(|x| **x > 1).count(),
    }
}

fn main() {
    let mut list = vec![1u8, 2, 3];
    println!("{} {}", size::<Number>(&7), size::<Bytes>(&list));
    list.push(9);
    println!("{} {:?}", size::<Bytes>(&list), Bytes::lent(&list));
    let none: Vec<u8> = Vec::new();
    let bytes = Bytes { own: vec![5, 6] };
    println!("{:?} {:?}", bytes.part(&list), bytes.part(&none));
    println!("{:?} {:?}", Number.part(&3), Number::lent(&4) == ValueRef::Num(4));
    println!("{:?} {:?}", Bytes::known(list), Number::known(1));
}
