//! An `Option<&Vec<u8>>` whose bytes go into the answer, as `ReflectOptionalRef::new_from_option` in protobuf, and an
//! `Option<&String>` of which the answer keeps nothing.

#[derive(Debug)]
enum Seen<'a> {
    Name(String),
    Bytes(&'a [u8]),
}

fn named(value: &String) -> Seen<'static> {
    Seen::Name(value.clone())
}

fn bytes(value: &Vec<u8>) -> Seen<'_> {
    Seen::Bytes(value)
}

fn length(value: &String) -> usize {
    value.len()
}

fn from_bytes(value: Option<&Vec<u8>>) -> Option<Seen<'_>> {
    if let Some(v) = value { Some(bytes(v)) } else { None }
}

fn seen<'a>(value: Option<&'a Vec<u8>>, other: &'a [u8]) -> Seen<'a> {
    match value {
        Some(v) => bytes(v),
        None => Seen::Bytes(other),
    }
}

fn length_of(value: Option<&String>) -> usize {
    if let Some(v) = value { length(v) } else { 0 }
}

fn main() {
    let name = Some("a name".to_string());
    let data = Some(vec![1u8, 2]);
    println!("{:?} {:?}", from_bytes(data.as_ref()), from_bytes(None));
    println!("{:?} {:?}", seen(data.as_ref(), &[9]), seen(None, &[9]));
    println!("{} {}", length_of(name.as_ref()), length_of(None));
    println!("{:?}", named(&"copied".to_string()));
}
