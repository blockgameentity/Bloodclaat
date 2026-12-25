// A generic struct with a `&'static str` and `&mut self` methods, taken by value: no reader,
// so no copy of it is made first. serde's SerializeTupleStruct<E> and its kin.
use std::marker::PhantomData;

#[derive(Debug)]
struct Fail;

enum Content {
    Tuple(&'static str, Vec<u32>),
}

struct Parts<E> {
    name: &'static str,
    fields: Vec<u32>,
    error: PhantomData<E>,
}

trait End<E> {
    fn add(&mut self, n: u32);
    fn end(self) -> Result<Content, E>;
}

impl<E: std::fmt::Debug> End<E> for Parts<E> {
    fn add(&mut self, n: u32) {
        self.fields.push(n);
    }

    fn end(self) -> Result<Content, E> {
        Ok(Content::Tuple(self.name, self.fields))
    }
}

fn main() {
    let mut parts: Parts<Fail> = Parts { name: "pair", fields: vec![3, 5], error: PhantomData };
    parts.add(8);
    match parts.end() {
        Ok(Content::Tuple(name, fields)) => println!("{} {:?}", name, fields),
        Err(e) => println!("{:?}", e),
    }
}
