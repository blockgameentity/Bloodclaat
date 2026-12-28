//! A list lent to a trait's function that only asks something of it, and then lent on into the answer, as
//! `ReflectOptionalRef::new_filter_non_zero` in protobuf.

#[derive(Debug)]
enum Seen<'a> {
    Number(u32),
    Bytes(&'a [u8]),
}

trait Runtime {
    type Value;

    fn seen(value: &Self::Value) -> Seen<'_>;
    fn is_set(value: &Self::Value) -> bool;
}

struct Numbers;
struct Lists;

impl Runtime for Numbers {
    type Value = u32;

    fn seen(value: &u32) -> Seen<'_> {
        Seen::Number(*value)
    }

    fn is_set(value: &u32) -> bool {
        *value != 0
    }
}

impl Runtime for Lists {
    type Value = Vec<u8>;

    fn seen(value: &Vec<u8>) -> Seen<'_> {
        Seen::Bytes(value.as_slice())
    }

    fn is_set(value: &Vec<u8>) -> bool {
        !value.is_empty()
    }
}

trait Value: Sized {
    type Runtime: Runtime<Value = Self>;
}

impl Value for u32 {
    type Runtime = Numbers;
}

impl Value for Vec<u8> {
    type Runtime = Lists;
}

#[derive(Debug)]
struct Optional<'a> {
    value: Option<Seen<'a>>,
}

impl<'a> Optional<'a> {
    fn some_from<V: Value>(value: &'a V) -> Optional<'a> {
        Optional { value: Some(V::Runtime::seen(value)) }
    }

    fn where_set<V: Value>(value: &'a V) -> Optional<'a> {
        if V::Runtime::is_set(value) { Optional::some_from(value) } else { Optional { value: None } }
    }

    fn list_where_set(value: &'a Vec<u8>) -> Optional<'a> {
        if Lists::is_set(value) { Optional::some_from(value) } else { Optional { value: None } }
    }
}

fn main() {
    let list = vec![1u8, 2];
    println!("{:?} {:?}", Optional::where_set(&list), Optional::where_set(&Vec::<u8>::new()));
    println!("{:?} {:?}", Optional::where_set(&7u32), Optional::where_set(&0u32));
    println!("{:?} {}", Optional::list_where_set(&list), list.len());
}
