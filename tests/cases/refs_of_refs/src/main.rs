//@ gaps-in: serde_json
//@ gaps-in: serde_core
//@ gaps-in: indexmap
//@ gaps-in: hashbrown
//@ gaps-in: equivalent
//@ gaps-in: foldhash
//@ gaps-in: memchr
//@ gaps-in: itoa
//@ gaps-in: zmij
//! A generic function is called with a reference to a reference to a text: `&T` is then three
//! references deep, and the one that takes the text takes it as it is, as serde_json's `to_value`
//! and `serialize_key` do. A list of values is written from its iterator, whose length is asked
//! for first.
use serde_json::{json, Value};
use std::collections::BTreeMap;

trait Label {
    fn label(&self) -> String;
}

impl Label for str {
    fn label(&self) -> String {
        format!("<{self}>")
    }
}

impl<T: Label + ?Sized> Label for &T {
    fn label(&self) -> String {
        (**self).label()
    }
}

fn show<T: Label + ?Sized>(value: &T) -> String {
    value.label()
}

fn made<T: Label>(value: T) -> String {
    value.label()
}

fn main() {
    let word = "one";
    let owned = String::from("two");
    println!("{} {} {}", show(word), show(&word), show(&&word));
    println!("{} {}", made(&word), made(&&word));

    for part in ["a", "b"].iter().filter(|p| **p != "a") {
        println!("{} {}", json!(part), json!({ "part": &part }));
        println!("{}", serde_json::to_value(&part).unwrap());
    }

    let mut map: BTreeMap<&String, u8> = BTreeMap::new();
    map.insert(&owned, 7);
    println!("{}", serde_json::to_string(&map).unwrap());

    let list = Value::Array(vec![json!(1), json!("x"), json!([true, null])]);
    println!("{list}");
    println!("{list:#}");
}
