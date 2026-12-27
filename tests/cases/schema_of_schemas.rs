// A tree of `static`s through an enum of `&'static` references, as aws-smithy-schema's `Schema` with its
// `SchemaMembers`: a list of them, one, and two, made by `const fn`s, looked up, and answered for good.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Text,
    Structure,
    List,
    Map,
}

#[derive(Debug)]
struct Schema {
    name: &'static str,
    shape: Shape,
    members: Members,
    xml_name: Option<&'static str>,
}

#[derive(Debug)]
enum Members {
    None,
    Struct { members: &'static [&'static Schema] },
    List { member: &'static Schema },
    Map { key: &'static Schema, value: &'static Schema },
}

impl Schema {
    const EMPTY: Self = Self { name: "", shape: Shape::Text, members: Members::None, xml_name: None };

    const fn new(name: &'static str, shape: Shape) -> Self {
        Self { name, shape, ..Self::EMPTY }
    }
    const fn new_struct(name: &'static str, members: &'static [&'static Schema]) -> Self {
        Self { name, shape: Shape::Structure, members: Members::Struct { members }, ..Self::EMPTY }
    }
    const fn new_list(name: &'static str, member: &'static Schema) -> Self {
        Self { name, shape: Shape::List, members: Members::List { member }, ..Self::EMPTY }
    }
    const fn new_map(name: &'static str, key: &'static Schema, value: &'static Schema) -> Self {
        Self { name, shape: Shape::Map, members: Members::Map { key, value }, ..Self::EMPTY }
    }
    const fn with_xml_name(mut self, name: &'static str) -> Self {
        self.xml_name = Some(name);
        self
    }
    fn members(&self) -> &[&Schema] {
        match &self.members {
            Members::Struct { members } => members,
            _ => &[],
        }
    }
    fn by_index(&self, index: usize) -> Option<&Schema> {
        match &self.members {
            Members::Struct { members } => members.get(index).copied(),
            _ => None,
        }
    }
    fn by_name(&self, name: &str) -> Option<&Schema> {
        match &self.members {
            Members::Struct { members } => members.iter().find(|m| m.name == name).copied(),
            _ => None,
        }
    }
    fn member(&self) -> Option<&Schema> {
        match &self.members {
            Members::List { member } => Some(member),
            Members::Map { value, .. } => Some(value),
            _ => None,
        }
    }
    fn member_static(&self) -> Option<&'static Schema> {
        match &self.members {
            Members::List { member } => Some(*member),
            Members::Map { value, .. } => Some(*value),
            _ => None,
        }
    }
    fn key_static(&self) -> Option<&'static Schema> {
        match &self.members {
            Members::Map { key, .. } => Some(*key),
            _ => None,
        }
    }
}

static NAME: Schema = Schema::new("name", Shape::Text).with_xml_name("Name");
static TAG: Schema = Schema::new("tag", Shape::Text);
static TAGS: Schema = Schema::new_list("tags", &TAG);
static EXTRA: Schema = Schema::new_map("extra", &NAME, &TAGS);
static USER: Schema = Schema::new_struct("user", &[&NAME, &TAGS, &EXTRA]);

struct Writer {
    open: Vec<&'static Schema>,
    entry: Option<Entry>,
}

struct Entry {
    value: Option<&'static Schema>,
    count: usize,
}

impl Writer {
    fn walk(&mut self, s: &'static Schema, depth: usize) {
        self.open.push(s);
        println!("{}{} {:?} {:?}", "  ".repeat(depth), s.name, s.shape, s.xml_name);
        for m in s.members() {
            println!("{}has {}", "  ".repeat(depth), m.name);
        }
        let before = self.entry.replace(Entry { value: s.member_static(), count: self.open.len() });
        if let Some(m) = s.member_static() {
            self.walk(m, depth + 1);
        }
        let mine = std::mem::replace(&mut self.entry, before).unwrap();
        println!("{} {:?}", mine.count, mine.value.map(|v| v.name));
        self.open.pop();
    }
}

fn main() {
    println!("{:?}", USER.by_index(0).map(|s| s.name));
    println!("{:?} {}", USER.by_index(2).map(|s| s.shape), USER.by_index(3).is_none());
    println!("{:?}", USER.by_name("tags").and_then(|s| s.member()).map(|s| s.name));
    println!("{:?} {}", EXTRA.key_static().map(|k| k.xml_name), NAME.member().is_none());
    println!("{:?}", TAGS);
    let mut w = Writer { open: Vec::new(), entry: None };
    w.walk(&USER, 0);
    w.walk(&EXTRA, 0);
    println!("{}", w.open.len());
}
