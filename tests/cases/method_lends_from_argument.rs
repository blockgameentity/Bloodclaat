// A trait method whose answer borrows its argument and not `self`, and `[]` answering a
// constant where nothing is found: serde_json's `Index::index_into` and `Value::index`.
use std::collections::BTreeMap;

#[derive(Clone)]
enum Value {
    Null,
    Object(BTreeMap<String, Value>),
}

trait Find {
    fn find_in<'v>(&self, v: &'v Value) -> Option<&'v Value>;
}

impl Find for str {
    fn find_in<'v>(&self, v: &'v Value) -> Option<&'v Value> {
        match v {
            Value::Object(map) => map.get(self),
            _ => None,
        }
    }
}

impl<'a, T: Find + ?Sized> Find for &'a T {
    fn find_in<'v>(&self, v: &'v Value) -> Option<&'v Value> {
        (**self).find_in(v)
    }
}

impl Value {
    fn get<I: Find>(&self, index: I) -> Option<&Value> {
        index.find_in(self)
    }
}

impl<I: Find> std::ops::Index<I> for Value {
    type Output = Value;

    fn index(&self, index: I) -> &Value {
        static NULL: Value = Value::Null;
        index.find_in(self).unwrap_or(&NULL)
    }
}

fn name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Object(_) => "object",
    }
}

fn main() {
    let mut map = BTreeMap::new();
    map.insert("a".to_string(), Value::Null);
    map.insert("b".to_string(), Value::Object(BTreeMap::new()));
    let v = Value::Object(map);
    println!("{} {}", v.get("a").is_some(), v.get("z").is_some());
    println!("{} {}", name(&v["b"]), name(&v["z"]));
}
