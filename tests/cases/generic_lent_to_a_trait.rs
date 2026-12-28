//! A generic parameter lent to a trait's function whose answer lends it on, as the generic form of `some_from` in protobuf.

#[derive(Debug)]
enum Seen<'a> {
    Number(u32),
    Text(&'a str),
    Bytes(&'a [u8]),
}

trait Runtime<V> {
    fn seen(value: &V) -> Seen<'_>;
}

struct Numbers;
struct Texts;
struct Lists;

impl Runtime<u32> for Numbers {
    fn seen(value: &u32) -> Seen<'_> {
        Seen::Number(*value)
    }
}

impl Runtime<String> for Texts {
    fn seen(value: &String) -> Seen<'_> {
        Seen::Text(value)
    }
}

impl Runtime<Vec<u8>> for Lists {
    fn seen(value: &Vec<u8>) -> Seen<'_> {
        Seen::Bytes(value)
    }
}

#[derive(Debug)]
struct Optional<'a> {
    value: Option<Seen<'a>>,
}

fn some_from<'a, V, R: Runtime<V>>(value: &'a V) -> Optional<'a> {
    Optional { value: Some(R::seen(value)) }
}

fn main() {
    println!("{:?}", some_from::<u32, Numbers>(&7));
    println!("{:?}", some_from::<String, Texts>(&"text".to_string()));
    let list = vec![1u8, 2];
    println!("{:?} {}", some_from::<Vec<u8>, Lists>(&list), list.len());
}
