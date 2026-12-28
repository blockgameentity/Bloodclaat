//@ gap: a boxed iterator over items with a lent slice
//! protobuf's `ReflectRepeatedIter`, a `Box<dyn Iterator<Item = ReflectValueRef<'a>> + 'a>`. To be stepped the iterator is taken
//! out of its enum and put back, and Blood lets nothing that it lent outlast that.
#[derive(Clone)]
struct Kind {
    name: String,
}

#[derive(Clone)]
enum ValueRef<'a> {
    Bytes(&'a [u8]),
    Enum(Kind),
}

struct Values<'a> {
    of: Box<dyn Iterator<Item = ValueRef<'a>> + 'a>,
}

impl<'a> Values<'a> {
    fn new(of: impl Iterator<Item = ValueRef<'a>> + 'a) -> Values<'a> {
        Values { of: Box::new(of) }
    }
}

fn shown(v: ValueRef) {
    match v {
        ValueRef::Bytes(b) => println!("{}", b.len()),
        ValueRef::Enum(k) => println!("{}", k.name),
    }
}

fn main() {
    let items = vec![ValueRef::Bytes(b"ab"), ValueRef::Enum(Kind { name: "k".to_string() }), ValueRef::Bytes(b"c")];
    let mut values = Values::new(items.into_iter());
    while let Some(v) = values.of.next() {
        shown(v);
    }
}
