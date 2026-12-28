//@ gap: a value in an `Option` changed by a closure that answers what may be lent of it
//! `self.entries.as_mut().and_then(|e| e.next())` of an iterator that lends its items, as protobuf's `UnknownFieldsIter`: Blood
//! changes nothing inside an `Option`, and what is taken out to be changed cannot be put back while a part of it is lent.
struct Lists<'a> {
    rest: &'a [u8],
    number: u32,
}

struct Entries<'a> {
    entries: Option<Lists<'a>>,
}

#[derive(Debug)]
enum Value<'a> {
    Bytes(&'a [u8]),
}

impl<'a> Iterator for Lists<'a> {
    type Item = (u32, Value<'a>);
    fn next(&mut self) -> Option<(u32, Value<'a>)> {
        if self.rest.is_empty() {
            return None;
        }
        let one = &self.rest[..1];
        self.rest = &self.rest[1..];
        self.number += 1;
        Some((self.number, Value::Bytes(one)))
    }
}

impl<'a> Iterator for Entries<'a> {
    type Item = (u32, Value<'a>);
    fn next(&mut self) -> Option<(u32, Value<'a>)> {
        self.entries.as_mut().and_then(|e| e.next())
    }
}

fn main() {
    let bytes = vec![1u8, 2, 3];
    let mut all = Entries { entries: Some(Lists { rest: &bytes, number: 0 }) };
    while let Some((n, v)) = all.next() {
        println!("{} {:?}", n, v);
    }
    println!("{}", Entries { entries: None }.count());
}
