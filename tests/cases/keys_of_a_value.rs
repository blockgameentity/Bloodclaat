// A tree of values indexed by any key that finds something in it, by a name that was given, and
// lists that may not be there.
use std::collections::HashMap;
use std::ops::Index;

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Null,
    Text(String),
    List(Vec<Value>),
    Map(Vec<(String, Value)>),
}

static NULL: Value = Value::Null;

trait Key {
    fn find<'a>(&self, v: &'a Value) -> Option<&'a Value>;
}

impl Key for str {
    fn find<'a>(&self, v: &'a Value) -> Option<&'a Value> {
        match v {
            Value::Map(m) => {
                for (k, v) in m {
                    if k == self {
                        return Some(v);
                    }
                }
                None
            }
            _ => None,
        }
    }
}

impl Key for usize {
    fn find<'a>(&self, v: &'a Value) -> Option<&'a Value> {
        match v {
            Value::List(l) => l.get(*self),
            _ => None,
        }
    }
}

impl<T: ?Sized + Key> Key for &T {
    fn find<'a>(&self, v: &'a Value) -> Option<&'a Value> {
        (**self).find(v)
    }
}

impl<I: Key> Index<I> for Value {
    type Output = Value;
    fn index(&self, key: I) -> &Value {
        key.find(self).unwrap_or(&NULL)
    }
}

impl Value {
    fn as_list(&self) -> Option<&Vec<Value>> {
        match self {
            Value::List(l) => Some(l),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(t) => Some(t),
            _ => None,
        }
    }
}

fn arr(v: &Value) -> &[Value] {
    v.as_list().map(Vec::as_slice).unwrap_or_default()
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn point(v: &Value, k: &str) -> (String, String) {
    (s(&v["span"][k]["line"]).to_owned(), s(&v["span"][k]["column"]).to_owned())
}

fn started(v: &Value) -> HashMap<usize, String> {
    let mut runs = HashMap::new();
    for run in arr(&v["runs"]) {
        let at = run["first"].as_str().or(run["second"].as_str());
        runs.insert(s(&run["id"]).len(), at.unwrap_or("").to_owned());
    }
    runs
}

fn text(t: &str) -> Value {
    Value::Text(t.to_string())
}

fn map(of: Vec<(&str, Value)>) -> Value {
    Value::Map(of.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn main() {
    let span = map(vec![("start", map(vec![("line", text("3")), ("column", text("9"))]))]);
    let runs = Value::List(vec![
        map(vec![("id", text("a")), ("first", text("1"))]),
        map(vec![("id", text("bb")), ("second", text("2"))]),
        map(vec![("id", text("ccc"))]),
    ]);
    let v = map(vec![("span", span), ("runs", runs)]);
    println!("{:?} {:?}", point(&v, "start"), point(&v, "end"));
    println!("{} {}", arr(&v["runs"]).len(), arr(&v["none"]).len());
    println!("{:?}", v["runs"][1]);
    let mut all: Vec<_> = started(&v).into_iter().collect();
    all.sort();
    println!("{all:?}");
    for pool in ["runs", "none"] {
        for id in arr(&v[pool]) {
            println!("{pool} {}", s(&id["id"]));
        }
    }
}
