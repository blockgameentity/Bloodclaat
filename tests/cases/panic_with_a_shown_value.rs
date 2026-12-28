//! A function that only panics, showing what it was given, where its answer may hold a lent slice: protobuf's
//! `into_static_value_ref(value: V) -> ReflectValueRef<'static>`. An answer made of a text that is only shown would be lent by
//! it, so `panic` takes the text. A message that is a value itself is given as a text of its own and stays there.
use std::fmt::Debug;

#[derive(Debug, Clone, Copy)]
enum ValueRef<'a> {
    Num(u32),
    Bytes(&'a [u8]),
}

trait Kind {
    type Value: Debug;
    fn into_static(value: Self::Value) -> ValueRef<'static> {
        panic!("value {:?} cannot be converted to static ref", value)
    }
}

struct Number;
struct Bytes;

impl Kind for Number {
    type Value = u32;
    fn into_static(value: u32) -> ValueRef<'static> {
        ValueRef::Num(value)
    }
}

impl Kind for Bytes {
    type Value = Vec<u8>;
}

fn named<'a>(n: u32, why: &str) -> ValueRef<'a> {
    match n {
        0 => panic!("{}", why),
        1 => panic!("{why} again"),
        _ => ValueRef::Num(n),
    }
}

fn given(of: Option<&'static [u8]>, why: &str) -> ValueRef<'static> {
    ValueRef::Bytes(of.expect(why))
}

fn main() {
    let why = String::from("nothing there");
    println!("{:?}", Number::into_static(3));
    let list = vec![1u8, 2];
    println!("{:?}", named(2, &why));
    println!("{:?} {}", given(Some(b"ab"), &why), why);
    let asked = std::env::args().count() as u32;
    if asked > 5 {
        println!("{:?}", named(asked - 6, &why));
    }
    println!("{:?}", Bytes::into_static(list));
}
