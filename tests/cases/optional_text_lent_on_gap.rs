//@ gap: Optional.from_text: the text of an `Option<&String>` parameter lent on into the answer
//! An `Option<&String>` whose text goes into the answer, and a list lent on into one, as `ReflectOptionalRef::new_from_option` and
//! `some_from` in protobuf.

#[derive(Debug)]
enum Seen<'a> {
    Text(&'a str),
    Bytes(&'a [u8]),
}

fn text(value: &String) -> Seen<'_> {
    Seen::Text(value)
}

fn bytes(value: &Vec<u8>) -> Seen<'_> {
    Seen::Bytes(value)
}

#[derive(Debug)]
struct Optional<'a> {
    kind: &'static str,
    value: Option<Seen<'a>>,
}

impl<'a> Optional<'a> {
    fn none(kind: &'static str) -> Optional<'a> {
        Optional { kind, value: None }
    }

    fn some(kind: &'static str, value: Seen<'a>) -> Optional<'a> {
        Optional { kind, value: Some(value) }
    }

    fn some_from_text(value: &'a String) -> Optional<'a> {
        Optional::some("text", text(value))
    }

    fn some_from_bytes(value: &'a Vec<u8>) -> Optional<'a> {
        Optional::some("bytes", bytes(value))
    }

    fn from_text(value: Option<&'a String>) -> Optional<'a> {
        if let Some(v) = value { Optional::some_from_text(v) } else { Optional::none("text") }
    }

    fn from_bytes(value: Option<&'a Vec<u8>>) -> Optional<'a> {
        if let Some(v) = value { Optional::some_from_bytes(v) } else { Optional::none("bytes") }
    }
}

struct Message {
    name: Option<String>,
    data: Option<Vec<u8>>,
}

impl Message {
    fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }
}

fn main() {
    let full = Message { name: Some("a name".to_string()), data: Some(vec![1, 2]) };
    let empty = Message { name: None, data: None };
    for m in [&full, &empty] {
        println!("{:?} {:?}", Optional::from_text(m.name.as_ref()), Optional::from_text(m.name()));
        println!("{:?}", Optional::from_bytes(m.data.as_ref()));
    }
    let own = "own".to_string();
    println!("{:?} {:?}", Optional::from_text(Some(&own)), Optional::from_text(None));
    println!("{own}");
}
