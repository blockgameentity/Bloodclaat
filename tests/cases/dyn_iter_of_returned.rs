#[derive(Default)]
struct Str(String);

impl From<&'static str> for Str {
    fn from(s: &'static str) -> Str {
        Str(s.to_owned())
    }
}

#[derive(Default)]
struct Value {
    name: Str,
    hidden: bool,
}

impl Value {
    pub fn new(name: impl Into<Str>) -> Self {
        Self { name: name.into(), ..Default::default() }
    }
}

trait Parser {
    fn values(&self) -> Option<Box<dyn Iterator<Item = Value> + '_>> {
        None
    }
}

struct Plain;
struct Switch;

impl Switch {
    fn all() -> impl Iterator<Item = Value> {
        ["true", "false"].iter().copied().map(Value::new)
    }
}

impl Parser for Plain {}

impl Parser for Switch {
    fn values(&self) -> Option<Box<dyn Iterator<Item = Value> + '_>> {
        Some(Box::new(Switch::all()))
    }
}

fn show(p: &dyn Parser) -> String {
    match p.values() {
        None => "-".to_owned(),
        Some(values) => values.filter(|v| !v.hidden).map(|v| v.name.0).collect::<Vec<_>>().join(","),
    }
}

fn main() {
    println!("{} {}", show(&Plain), show(&Switch));
}
