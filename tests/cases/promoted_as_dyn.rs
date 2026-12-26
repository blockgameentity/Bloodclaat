//! `&Made(PhantomData::<M>)` in a `let` is a `&'static`, kept in a field as `&'static dyn Factory`
//! by a struct a generic function makes, as the message factories of protobuf's reflection are.
use std::marker::PhantomData;

pub trait Factory: Send + Sync + 'static {
    fn make(&self) -> Box<dyn Shape>;
    fn sides(&self) -> u32;
}

pub trait Shape {
    fn area(&self) -> u32;
}

#[derive(Default)]
struct Square(u32);
#[derive(Default)]
struct Line;

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0 + 4
    }
}
impl Shape for Line {
    fn area(&self) -> u32 {
        0
    }
}

trait Sided {
    const SIDES: u32;
}
impl Sided for Square {
    const SIDES: u32 = 4;
}
impl Sided for Line {
    const SIDES: u32 = 1;
}

struct Made<M>(pub PhantomData<M>);

impl<M: Shape + Default + Sided + Send + Sync + 'static> Factory for Made<M> {
    fn make(&self) -> Box<dyn Shape> {
        let m: M = Default::default();
        Box::new(m)
    }
    fn sides(&self) -> u32 {
        M::SIDES
    }
}

pub struct Data {
    name: &'static str,
    fields: Vec<u32>,
    factory: &'static dyn Factory,
}

impl Data {
    fn of<M: Shape + Default + Sided + Send + Sync + 'static>(name: &'static str, fields: Vec<u32>) -> Data {
        let factory = &Made(PhantomData::<M>);
        Data { name, fields, factory }
    }
}

struct Kept {
    factory: &'static dyn Factory,
    count: usize,
}

fn kept(data: Data) -> Kept {
    let Data { name, fields, factory } = data;
    println!("{name} {fields:?}");
    Kept { factory, count: fields.len() }
}

fn main() {
    let all = vec![Data::of::<Square>("square", vec![1, 2]), Data::of::<Line>("line", vec![])];
    for d in all {
        println!("{}", d.factory.sides());
        let k = kept(d);
        println!("{} {} {}", k.factory.make().area(), k.factory.sides(), k.count);
    }
}
