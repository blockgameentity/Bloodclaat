//! `accessor.get_field(m)` in an arm: a parameter lent on to a method that answers a value with a slice of it, where that
//! value can hold one of the parameter's type as well, as protobuf's `GeneratedFieldAccessor::get_reflect`. Beside it a
//! function of the same form that is named as a value, whose type says how it takes its parameter.
use std::fmt::Debug;

trait Message: Debug {
    fn bytes(&self) -> &[u8];
    fn id(&self) -> u32;
}

#[derive(Debug, Clone)]
struct Plain {
    data: Vec<u8>,
    id: u32,
}

impl Message for Plain {
    fn bytes(&self) -> &[u8] {
        &self.data
    }
    fn id(&self) -> u32 {
        self.id
    }
}

#[derive(Debug)]
enum Value<'a> {
    Num(u32),
    Bytes(&'a [u8]),
    Message(&'a dyn Message),
}

#[derive(Debug)]
enum Field<'a> {
    Optional(Value<'a>),
    Repeated(Value<'a>, usize),
}

trait Get {
    fn get_field<'a>(&self, m: &'a dyn Message) -> Value<'a>;
}

struct Whole;
struct Part {
    from: usize,
}

impl Get for Whole {
    fn get_field<'a>(&self, m: &'a dyn Message) -> Value<'a> {
        Value::Message(m)
    }
}

impl Get for Part {
    fn get_field<'a>(&self, m: &'a dyn Message) -> Value<'a> {
        if self.from > 9 { Value::Num(m.id()) } else { Value::Bytes(&m.bytes()[self.from..]) }
    }
}

struct Holder {
    accessor: Box<dyn Get>,
}

enum Version {
    Singular(Holder),
    Repeated(Holder),
}

enum Accessor {
    V2(Version),
}

impl Accessor {
    fn get_reflect<'a>(&self, m: &'a dyn Message) -> Field<'a> {
        match self {
            Accessor::V2(Version::Singular(a)) => Field::Optional(a.accessor.get_field(m)),
            Accessor::V2(Version::Repeated(a)) => Field::Repeated(a.accessor.get_field(m), 2),
        }
    }
}

fn first(p: &Plain) -> Value<'_> {
    data_of(p)
}

fn data_of(p: &Plain) -> Value<'_> {
    Value::Bytes(&p.data)
}

fn shown(p: &Plain, how: fn(&Plain) -> Value<'_>) -> String {
    format!("{:?}", how(p))
}

fn all_of<'a>(all: &[Accessor], m: &'a dyn Message) -> Vec<Field<'a>> {
    all.iter().map(|a| a.get_reflect(m)).collect()
}

fn main() {
    let m = Plain { data: vec![1, 2, 3], id: 8 };
    let all = [
        Accessor::V2(Version::Singular(Holder { accessor: Box::new(Whole) })),
        Accessor::V2(Version::Repeated(Holder { accessor: Box::new(Part { from: 1 }) })),
        Accessor::V2(Version::Singular(Holder { accessor: Box::new(Part { from: 10 }) })),
    ];
    let fields = all_of(&all, &m);
    println!("{:?}", fields);
    println!("{} {:?}", shown(&m, first), first(&m));
}
