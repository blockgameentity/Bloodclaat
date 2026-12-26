//! `impl<I, T> From<I>` over `I: IntoIterator<Item = T>, T: Into<V>` where `V` is the program's own,
//! as clap's `PossibleValuesParser`.
#[derive(Clone)]
struct Value {
    name: String,
}

impl From<&'static str> for Value {
    fn from(s: &'static str) -> Self {
        Value { name: s.to_string() }
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value { name: s }
    }
}

struct Values(Vec<Value>);

impl<I, T> From<I> for Values
where
    I: IntoIterator<Item = T>,
    T: Into<Value>,
{
    fn from(values: I) -> Self {
        Self(values.into_iter().map(|t| t.into()).collect())
    }
}

impl Values {
    fn new(values: impl Into<Values>) -> Self {
        values.into()
    }
}

fn shown(v: &Values) -> String {
    v.0.iter().map(|v| v.name.as_str()).collect::<Vec<_>>().join(",")
}

pub fn run() -> String {
    let array = Values::new(["auto", "never"]);
    let list = Values::new(vec!["x".to_string()]);
    let value = Values::new([Value { name: "v".to_string() }]);
    format!("{} {} {}", shown(&array), shown(&list), shown(&value))
}
