//! `next` of an iterator over lists that answers a slice of the item, straight, in the arm of an `if let` and through
//! `map` over the pairs of a map: protobuf's `UnknownValuesIter` and `DynamicMapIterImpl`. What is answered outlives the step.
use std::collections::{HashMap, hash_map};
use std::slice;

#[derive(Debug, Clone, PartialEq)]
enum ValueRef<'a> {
    Num(u32),
    Text(&'a str),
    Bytes(&'a [u8]),
}

enum Value {
    Num(u32),
    Text(String),
    Bytes(Vec<u8>),
}

impl Value {
    fn lent(&self) -> ValueRef<'_> {
        match self {
            Value::Num(n) => ValueRef::Num(*n),
            Value::Text(t) => ValueRef::Text(t),
            Value::Bytes(b) => ValueRef::Bytes(b),
        }
    }
}

struct Values<'a> {
    nums: slice::Iter<'a, u32>,
    lists: slice::Iter<'a, Vec<u8>>,
}

impl<'a> Iterator for Values<'a> {
    type Item = ValueRef<'a>;
    fn next(&mut self) -> Option<ValueRef<'a>> {
        if let Some(n) = self.nums.next() {
            return Some(ValueRef::Num(*n));
        }
        if let Some(list) = self.lists.next() {
            return Some(ValueRef::Bytes(&list));
        }
        None
    }
}

struct Pairs<'a> {
    iter: hash_map::Iter<'a, u32, Value>,
}

impl<'a> Pairs<'a> {
    fn step(&mut self) -> Option<(ValueRef<'a>, ValueRef<'a>)> {
        self.iter.next().map(|(k, v)| (ValueRef::Num(*k), v.lent()))
    }
}

struct Each<'a> {
    iter: slice::Iter<'a, Value>,
}

impl<'a> Each<'a> {
    fn step(&mut self) -> Option<ValueRef<'a>> {
        self.iter.next().map(|v| v.lent())
    }
}

fn main() {
    let nums = [4, 5];
    let lists = vec![vec![1u8, 2], vec![], vec![3]];
    let mut values = Values { nums: nums.iter(), lists: lists.iter() };
    while let Some(v) = values.next() {
        println!("{v:?}");
    }
    println!("{:?}", values.next());
    let mut values = Values { nums: nums[..1].iter(), lists: lists.iter() };
    println!("{:?}", values.next());
    println!("{:?}", values.next());

    let map = HashMap::from([(7, Value::Bytes(vec![9, 8]))]);
    let mut pairs = Pairs { iter: map.iter() };
    println!("{:?}", pairs.step());
    println!("{:?}", pairs.step());

    let each = [Value::Text("t".to_string()), Value::Num(1), Value::Bytes(vec![6])];
    let mut each = Each { iter: each.iter() };
    while let Some(v) = each.step() {
        println!("{v:?}");
    }
}
