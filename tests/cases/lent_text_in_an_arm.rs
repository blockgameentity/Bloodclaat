//! A text and a list lent out of an enum into one that holds references: protobuf's `ReflectValueBox::as_value_ref`.
#[derive(Debug, Clone, PartialEq)]
struct Kind {
    name: String,
}

#[derive(Debug, Clone)]
enum ValueRef<'a> {
    Num(u32),
    Text(&'a str),
    Bytes(&'a [u8]),
    Enum(Kind, i32),
}

enum ValueBox {
    Num(u32),
    Text(String),
    Bytes(Vec<u8>),
    Enum(Kind, i32),
}

impl ValueBox {
    fn as_ref(&self) -> ValueRef {
        match self {
            ValueBox::Num(v) => ValueRef::Num(*v),
            ValueBox::Text(v) => ValueRef::Text(v.as_str()),
            ValueBox::Bytes(v) => ValueRef::Bytes(v.as_slice()),
            ValueBox::Enum(k, v) => ValueRef::Enum(k.clone(), *v),
        }
    }
}

fn main() {
    let kind = Kind { name: "k".to_string() };
    for v in [ValueBox::Num(3), ValueBox::Text("ab".to_string()), ValueBox::Bytes(vec![1, 2]), ValueBox::Enum(kind, 5)] {
        println!("{:?}", v.as_ref());
    }
}
