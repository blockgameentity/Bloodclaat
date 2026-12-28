//! A method that answers a `&'static str` asked beside another that takes the value: `f(self.name(), self.value())`.
use std::collections::BTreeMap;
pub trait Sum: Send {
    fn feed(&mut self, b: &[u8]);
    fn finish(self: Box<Self>) -> Vec<u8>;
}
pub trait Http: Sum {
    fn headers(self: Box<Self>) -> BTreeMap<String, String> {
        let mut m = BTreeMap::new();
        put(&mut m, self.name(), self.value());
        m
    }
    fn name(&self) -> &'static str;
    fn value(self: Box<Self>) -> String {
        let h = self.finish();
        format!("{:?}", &h[..])
    }
}
fn put(m: &mut BTreeMap<String, String>, k: &str, v: String) {
    m.insert(k.to_string(), v);
}
#[derive(Default)]
struct A(Vec<u8>);
#[derive(Default)]
struct B(u32);
const A_NAME: &str = "x-a";
impl Sum for A {
    fn feed(&mut self, b: &[u8]) {
        self.0.extend(b)
    }
    fn finish(self: Box<Self>) -> Vec<u8> {
        self.0
    }
}
impl Sum for B {
    fn feed(&mut self, b: &[u8]) {
        self.0 += b.len() as u32
    }
    fn finish(self: Box<Self>) -> Vec<u8> {
        self.0.to_le_bytes().to_vec()
    }
}
impl Http for A {
    fn name(&self) -> &'static str {
        A_NAME
    }
}
impl Http for B {
    fn name(&self) -> &'static str {
        "x-b"
    }
}
pub fn run() -> String {
    let mut a = Box::new(A::default());
    a.feed(b"abc");
    let first = a.headers();
    let mut all: Vec<Box<dyn Http>> = vec![Box::new(A::default()), Box::new(B::default())];
    let mut out = format!("{first:?}");
    for x in all.iter_mut() {
        x.feed(b"hi");
    }
    for x in all {
        out += x.name();
        out += &format!("{:?}", x.headers());
    }
    out
}
