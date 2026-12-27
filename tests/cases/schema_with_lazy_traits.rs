// A struct kept as a value that refers to a `LazyLock` for good, as aws-smithy-schema's `Schema` with its traits: the
// state a serializer keeps with such a schema is changed in place, taken out and put back.
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug)]
struct Traits {
    held: Option<HashMap<String, u32>>,
}
impl Traits {
    fn get(&self, name: &str) -> Option<u32> {
        self.held.as_ref().and_then(|t| t.get(name).copied())
    }
}

#[derive(Debug)]
enum Members {
    None,
    List { member: &'static Schema },
}
#[derive(Debug)]
struct Schema {
    name: &'static str,
    members: Members,
    traits: Option<&'static LazyLock<Traits>>,
}
impl Schema {
    const fn new(name: &'static str) -> Self {
        Self { name, members: Members::None, traits: None }
    }
    fn traits(&self) -> Option<&Traits> {
        self.traits.map(|lazy| &**lazy)
    }
    fn member(&self) -> Option<&'static Schema> {
        match &self.members {
            Members::List { member } => Some(member),
            Members::None => None,
        }
    }
}

static ITEM: Schema = Schema::new("item");
static LIST: Schema = Schema { name: "list", members: Members::List { member: &ITEM }, traits: None };

struct MapState {
    entry: String,
    value_schema: Option<&'static Schema>,
    expecting_key: bool,
}
struct Serializer {
    output: String,
    state: Option<MapState>,
}
impl Serializer {
    fn write(&mut self, text: &str) {
        if let Some(state) = &mut self.state {
            if state.expecting_key {
                self.output.push_str(&format!("<{}>{text}", state.entry));
                state.expecting_key = false;
            } else {
                let weight = state.value_schema.and_then(|s| s.traits()).and_then(|t| t.get("weight"));
                self.output.push_str(&format!("={text}:{weight:?}</{}>", state.entry));
                state.expecting_key = true;
            }
        } else {
            self.output.push_str(text);
        }
    }
    fn nested(&mut self, schema: &Schema) {
        let saved = self.state.take();
        self.write(schema.name);
        self.state = saved;
    }
}

fn main() {
    let mut s = Serializer { output: String::new(), state: None };
    s.write("start ");
    s.state = Some(MapState { entry: "entry".to_string(), value_schema: LIST.member(), expecting_key: true });
    s.write("k");
    s.nested(&LIST);
    s.write("v");
    let old = s.state.replace(MapState { entry: "other".to_string(), value_schema: Some(&LIST), expecting_key: true });
    println!("{:?}", old.map(|o| (o.entry, o.value_schema.map(|s| s.name), o.expecting_key)));
    s.write("k2");
    s.write("v2");
    println!("{}", s.output);
    println!("{:?} {:?}", ITEM.traits().and_then(|t| t.get("none")), LIST.traits().is_none());
}
