//! A type has a function of its own under the name that a trait gives one: `<Named as Kind>::lent` is the trait's.
#[derive(Debug, PartialEq)]
enum ValueRef<'a> {
    Num(i64),
    Bytes(&'a [u8]),
}

trait Kind {
    type Value;
    fn lent(value: &Self::Value) -> ValueRef<'_>;
    fn size(value: &Self::Value) -> usize;
}

struct Named;
struct Bytes(u8);

impl Named {
    fn lent(&self) -> i64 {
        12
    }
}

impl Bytes {
    fn size(value: u8) -> u8 {
        value + 1
    }
}

impl Kind for Named {
    type Value = i64;
    fn lent(value: &i64) -> ValueRef<'_> {
        ValueRef::Num(*value + 100)
    }
    fn size(value: &i64) -> usize {
        *value as usize
    }
}

impl Kind for Bytes {
    type Value = Vec<u8>;
    fn lent(value: &Vec<u8>) -> ValueRef<'_> {
        ValueRef::Bytes(value)
    }
    fn size(value: &Vec<u8>) -> usize {
        value.len()
    }
}

fn generic<K: Kind>(value: &K::Value) -> usize {
    K::size(value)
}

fn main() {
    println!("{} {:?} {}", Named.lent(), <Named as Kind>::lent(&1), Named::size(&3));
    let list = vec![4u8, 5];
    println!("{} {} {:?}", Bytes::size(1), <Bytes as Kind>::size(&list), Bytes::lent(&list));
    println!("{} {} {}", generic::<Named>(&9), generic::<Bytes>(&list), Bytes(3).0);
}
