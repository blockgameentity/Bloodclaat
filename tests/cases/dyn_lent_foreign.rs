use std::borrow::Cow;
trait Builder<'s> {
    fn clear(&mut self);
    fn push_str(&mut self, part: &'s str) -> bool;
}
impl<'s> Builder<'s> for Cow<'s, str> {
    fn clear(&mut self) {
        *self = Cow::Borrowed("");
    }
    fn push_str(&mut self, part: &'s str) -> bool {
        if self.is_empty() {
            *self = Cow::Borrowed(part);
        } else {
            let mut own = std::mem::take(self).into_owned();
            own.push_str(part);
            *self = Cow::Owned(own);
        }
        true
    }
}
trait Sink {
    fn report(&mut self, e: u32);
}
impl Sink for Option<u32> {
    fn report(&mut self, e: u32) {
        self.get_or_insert(e);
    }
}
struct TomlSink<S> {
    name: String,
    sink: S,
}
impl Sink for TomlSink<Option<u32>> {
    fn report(&mut self, e: u32) {
        self.name.push('!');
        self.sink.report(e);
    }
}
fn decode<'s>(raw: &'s str, out: &mut dyn Builder<'s>, errors: &mut dyn Sink) {
    out.clear();
    for part in raw.split(',') {
        if part.is_empty() {
            errors.report(raw.len() as u32);
            return;
        }
        out.push_str(part);
    }
}
fn key(raw: &str, errors: &mut dyn Sink) -> String {
    let mut decoded = Cow::Borrowed("");
    decode(raw, &mut decoded, errors);
    decoded.into_owned()
}
fn main() {
    let mut errors = TomlSink::<Option<u32>> { name: "doc".to_string(), sink: None };
    println!("{}", key("a,b", &mut errors));
    println!("{}", key("c,,d", &mut errors));
    println!("{}", key("e,", &mut errors));
    println!("{:?} {}", errors.sink, errors.name);
}
