//@ gap: of: the text of an `Option<&String>` parameter lent on into the answer
//! An `Option<&String>` whose text goes into an answer that lends text and no list.

#[derive(Debug)]
struct Named<'a> {
    text: &'a str,
}

fn named(value: &String) -> Named<'_> {
    Named { text: value }
}

fn of(value: Option<&String>) -> Named<'_> {
    if let Some(v) = value { named(v) } else { Named { text: "" } }
}

fn main() {
    let own = Some("own".to_string());
    println!("{:?} {:?}", of(own.as_ref()), of(None));
}
