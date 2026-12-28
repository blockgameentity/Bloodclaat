//! `V::Kind::shown(&self[index])` of a `Vec<V>`: an element handed to a function of a bound's associated type, which answers a
//! value with a slice of it, as protobuf's `ReflectRepeated for Vec<V>`. A copy of the element would end before the answer.
#[derive(Debug, PartialEq)]
enum Value<'a> {
    Num(u32),
    Bytes(&'a [u8]),
}

trait Kind {
    type Of;
    fn shown(value: &Self::Of) -> Value<'_>;
    fn is_set(value: &Self::Of) -> bool;
}

trait Shown: Sized {
    type Kind: Kind<Of = Self>;
}

struct KindNum;
struct KindBytes;

impl Kind for KindNum {
    type Of = u32;
    fn shown(value: &u32) -> Value<'_> {
        Value::Num(*value)
    }
    fn is_set(value: &u32) -> bool {
        *value != 0
    }
}

impl Kind for KindBytes {
    type Of = Vec<u8>;
    fn shown(value: &Vec<u8>) -> Value<'_> {
        Value::Bytes(value)
    }
    fn is_set(value: &Vec<u8>) -> bool {
        !value.is_empty()
    }
}

impl Shown for u32 {
    type Kind = KindNum;
}

impl Shown for Vec<u8> {
    type Kind = KindBytes;
}

trait Repeated {
    fn at(&self, index: usize) -> Value<'_>;
    fn set(&self) -> usize;
}

impl<V: Shown> Repeated for Vec<V> {
    fn at(&self, index: usize) -> Value<'_> {
        V::Kind::shown(&self[index])
    }
    fn set(&self) -> usize {
        self.iter().filter(|v| V::Kind::is_set(v)).count()
    }
}

fn main() {
    let nums: Vec<u32> = vec![4, 0, 6];
    let lists: Vec<Vec<u8>> = vec![vec![1, 2], vec![], vec![3]];
    println!("{:?} {:?} {}", nums.at(0), nums.at(2), nums.set());
    let held = lists.at(0);
    println!("{:?} {:?} {}", held, lists.at(1), lists.set());
    println!("{}", held == lists.at(2));
}
