//! A writer made from a writer that another made, each over the text of the one before, as aws-smithy-json's
//! `object.key("list").start_array()`.
pub struct Value<'a> { output: &'a mut String }
pub struct Group<'a> { json: &'a mut String, started: bool, end: char }

impl<'a> Value<'a> {
    pub fn new(output: &'a mut String) -> Self { Value { output } }
    pub fn text(self, text: &str) { self.output.push_str(text); }
    pub fn list(self) -> Group<'a> { Group::new(self.output, '[', ']') }
    pub fn object(self) -> Group<'a> { Group::new(self.output, '{', '}') }
}

impl<'a> Group<'a> {
    pub fn new(output: &'a mut String, start: char, end: char) -> Self {
        output.push(start);
        Group { json: output, started: false, end }
    }
    pub fn value(&mut self) -> Value<'_> {
        if self.started { self.json.push(','); }
        self.started = true;
        Value { output: self.json }
    }
    pub fn key(&mut self, key: &str) -> Value<'_> {
        if self.started { self.json.push(','); }
        self.started = true;
        self.json.push_str(key);
        self.json.push(':');
        Value::new(self.json)
    }
    pub fn finish(self) { self.json.push(self.end); }
}

fn fill(object: &mut Group, n: u32) {
    let mut list = object.key("n").list();
    for i in 0..n {
        let mut one = list.value().object();
        one.key("i").text(&i.to_string());
        one.finish();
    }
    list.finish();
    object.key("done").text("true");
}

pub fn run() -> String {
    let mut out = String::from("> ");
    let mut object = Group::new(&mut out, '{', '}');
    object.key("name").text("x");
    let mut list = object.key("list").list();
    list.value().text("1");
    let mut deep = list.value().list();
    deep.value().text("2");
    deep.finish();
    list.value().text("3");
    list.finish();
    fill(&mut object, 2);
    let mut inner = object.key("inner").object();
    inner.key("k").text("v");
    inner.finish();
    if out_is_open(&object) { object.key("last").text("0"); }
    object.finish();
    out.push_str(" <");
    out
}

fn out_is_open(group: &Group) -> bool { group.started && group.json.len() > 3 }
