//! What a key finds in a value is lent by the value, not by the key, also where a variant holds the
//! map in a struct of its own: the shape of serde_json's `Index`.
use std::collections::BTreeMap;

struct Fields {
    map: BTreeMap<String, Value>,
}

impl Fields {
    fn get(&self, key: &str) -> Option<&Value> {
        self.map.get(key)
    }
}

struct Id(String);

struct Pending {
    id: Id,
    at: u32,
}

struct Matcher {
    pending: Option<Pending>,
}

impl Matcher {
    fn pending_id(&self) -> Option<&Id> {
        self.pending.as_ref().map(|p| &p.id)
    }
}

enum Value {
    Number(u32),
    List(Vec<Value>),
    Object(Fields),
}

trait Key {
    fn seek<'v>(&self, v: &'v Value) -> Option<&'v Value>;
}

impl<K: Key> std::ops::Index<K> for Value {
    type Output = Value;

    fn index(&self, key: K) -> &Value {
        key.seek(self).unwrap()
    }
}

impl Key for usize {
    fn seek<'v>(&self, v: &'v Value) -> Option<&'v Value> {
        match v {
            Value::List(list) => list.get(*self),
            _ => None,
        }
    }
}

impl Key for str {
    fn seek<'v>(&self, v: &'v Value) -> Option<&'v Value> {
        match v {
            Value::Object(fields) => fields.get(self),
            _ => None,
        }
    }
}

impl Key for String {
    fn seek<'v>(&self, v: &'v Value) -> Option<&'v Value> {
        self[..].seek(v)
    }
}

fn number(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::List(list)) => format!("list of {}", list.len()),
        Some(Value::Object(_)) => "object".to_string(),
        None => "none".to_string(),
    }
}

pub fn run() -> String {
    let mut map = BTreeMap::new();
    map.insert("a".to_string(), Value::Number(7));
    map.insert("b".to_string(), Value::List(vec![Value::Number(1)]));
    let object = Value::Object(Fields { map });
    let list = Value::List(vec![Value::Number(3), Value::Number(4)]);
    let name = String::from("b");
    let mut out = vec![number("a".seek(&object)), number(name.seek(&object))];
    out.push(number("c".seek(&object)));
    out.push(number("a".seek(&list)));
    out.push(number(1usize.seek(&list)));
    out.push(number(2usize.seek(&list)));
    out.push(number(0usize.seek(&object)));
    out.push(number(Some(&list[1])));
    let matcher = Matcher { pending: Some(Pending { id: Id("p".to_string()), at: 3 }) };
    out.push(match matcher.pending_id() {
        Some(id) => format!("{} {}", id.0, matcher.pending.as_ref().map_or(0, |p| p.at)),
        None => "nothing pending".to_string(),
    });
    out.join(" ")
}
