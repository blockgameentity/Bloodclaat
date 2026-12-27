// A holder of a value and one of a part it lends, by a generic `map` whose `&M` is a struct with a lasting reference.
#[derive(Debug, Clone)]
pub struct Suite { id: u16, name: &'static str }
static SEVEN: Suite = Suite { id: 7, name: "seven" };
#[derive(Debug, Clone)]
pub struct New { suite: &'static Suite, ticket: Vec<u8> }
#[derive(Debug, Clone)]
pub enum Value { New(New), Old(u8) }

impl Value { fn new_one(&self) -> Option<&New> { match self { Value::New(n) => Some(n), Value::Old(_) => None } } }

#[derive(Debug)]
pub struct Retrieved<T> { value: T, at: u64 }

impl<T> Retrieved<T> {
    pub fn new(value: T, at: u64) -> Self { Self { value, at } }
    pub fn map<M>(&self, f: impl FnOnce(&T) -> Option<&M>) -> Option<Retrieved<&M>> {
        Some(Retrieved { value: f(&self.value)?, at: self.at })
    }
}

impl Retrieved<&New> { fn age(&self) -> u64 { self.at * 10 + self.value.suite.id as u64 } }

impl<T> std::ops::Deref for Retrieved<T> { type Target = T; fn deref(&self) -> &T { &self.value } }

fn resume<'a>(r: &'a Option<Retrieved<Value>>, wanted: Option<u16>) -> Option<Retrieved<&'a New>> {
    let r = match r { Some(r) if r.at > 0 => r, _ => return None };
    let Some(n) = r.map(|v| v.new_one()) else { return None };
    if let Some(s) = wanted { if s != n.suite.id { return None; } }
    Some(n)
}

pub fn run() -> String {
    let a = Some(Retrieved::new(Value::New(New { suite: &SEVEN, ticket: vec![1, 2] }), 3));
    let b = Some(Retrieved::new(Value::Old(1), 3));
    let c = Some(Retrieved::new(Value::New(New { suite: &SEVEN, ticket: vec![] }), 0));
    let got = resume(&a, Some(7));
    let shown = got.as_ref().map(|r| (r.age(), r.ticket.len(), r.suite.name));
    format!("{shown:?} {} {} {} {}", resume(&a, Some(8)).is_none(), resume(&b, None).is_none(), resume(&c, None).is_none(), resume(&a, None).is_some())
}
