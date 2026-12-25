//@ gap-beside: binding into an enum
//@ gap-beside: a `&mut` kept as a value, which would be a copy
// `if let Some(p) = v.as_map()`, where the method only answers what a variant holds: what is
// written through `p` is in `v` afterwards.
use std::collections::BTreeMap;

#[derive(Debug)]
enum Value {
    Object(BTreeMap<String, u32>),
    Array(Vec<u32>),
}

impl Value {
    fn as_object_mut(&mut self) -> Option<&mut BTreeMap<String, u32>> {
        match self {
            Value::Object(m) => Some(m),
            _ => None,
        }
    }

    fn as_array_mut(&mut self) -> Option<&mut Vec<u32>> {
        match self {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }
}

fn add(v: &mut Value, n: u32) {
    if let Some(properties) = v.as_object_mut() {
        properties.insert(n.to_string(), n);
    }
    if let Some(list) = v.as_array_mut() {
        list.push(n);
    }
}

fn main() {
    let mut map = Value::Object(BTreeMap::new());
    let mut list = Value::Array(Vec::new());
    add(&mut map, 1);
    add(&mut map, 2);
    add(&mut list, 3);
    println!("{map:?} {list:?}");
}
