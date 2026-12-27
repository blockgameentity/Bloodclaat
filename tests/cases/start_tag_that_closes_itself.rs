// Writers of one text that hand it on: the one of a start tag keeps it in an `Option`, takes it out to go on with the
// element, and closes the tag when dropped with it still there, as aws-smithy-xml's `ElWriter`.
use std::fmt::Write;
pub struct XmlWriter<'a> { doc: &'a mut String }
impl<'a> XmlWriter<'a> { pub fn new(doc: &'a mut String) -> Self { Self { doc } } }
impl XmlWriter<'_> {
    pub fn start_el<'b, 'c>(&'c mut self, tag: &'b str) -> ElWriter<'c, 'b> {
        write!(self.doc, "<{tag}").unwrap();
        ElWriter::new(self.doc, tag)
    }
}
pub struct ElWriter<'a, 'b> { start: &'b str, doc: Option<&'a mut String> }
impl<'a, 'b> ElWriter<'a, 'b> {
    fn new(doc: &'a mut String, start: &'b str) -> ElWriter<'a, 'b> { ElWriter { start, doc: Some(doc) } }
    pub fn write_attribute(&mut self, key: &str, value: &str) -> &mut Self {
        write!(self.doc(), " {}=\"{}\"", key, value).unwrap();
        self
    }
    pub fn write_ns(mut self, namespace: &str, prefix: Option<&str>) -> Self {
        match prefix {
            Some(prefix) => { write!(self.doc(), " xmlns:{}=\"{}\"", prefix, namespace).unwrap() }
            None => write!(self.doc(), " xmlns=\"{}\"", namespace).unwrap(),
        }
        self
    }
    fn write_end(doc: &mut String) { write!(doc, ">").unwrap(); }
    fn doc<'c>(&'c mut self) -> &'c mut String where 'a: 'c { self.doc.as_mut().unwrap() }
    pub fn finish(mut self) -> ScopeWriter<'a, 'b> {
        let doc = self.doc.take().unwrap();
        Self::write_end(doc);
        ScopeWriter { doc, start: self.start }
    }
}
impl Drop for ElWriter<'_, '_> {
    fn drop(&mut self) {
        if let Some(doc) = self.doc.take() { Self::write_end(doc); }
    }
}
pub struct ScopeWriter<'a, 'b> { doc: &'a mut String, start: &'b str }
impl Drop for ScopeWriter<'_, '_> { fn drop(&mut self) { write!(self.doc, "</{}>", self.start).unwrap(); } }
impl ScopeWriter<'_, '_> {
    pub fn data(&mut self, data: &str) { self.doc.write_str(data).unwrap(); }
    pub fn finish(self) {}
    pub fn start_el<'b, 'c>(&'c mut self, tag: &'b str) -> ElWriter<'c, 'b> {
        write!(self.doc, "<{tag}").unwrap();
        ElWriter::new(self.doc, tag)
    }
}
struct Tag { key: String, value: Option<String> }
// As a generated serializer: it is given the element to write.
fn tag(input: &Tag, writer: ElWriter) -> Result<(), String> {
    let mut scope = writer.finish();
    {
        let mut inner = scope.start_el("Key").finish();
        inner.data(input.key.as_str());
    }
    if let Some(value) = &input.value {
        if value == "bad" { return Err("bad value".to_string()); }
        let mut inner = scope.start_el("Value").finish();
        inner.data(value);
    }
    scope.finish();
    Ok(())
}
fn tags(all: &[Tag]) -> Result<String, String> {
    let mut out = String::new();
    {
        let mut writer = XmlWriter::new(&mut out);
        let mut root = writer.start_el("Tagging").write_ns("http://x", None).write_ns("http://y", Some("y"));
        root.write_attribute("n", "1").write_attribute("m", "2");
        let mut scope = root.finish();
        for one in all {
            let inner = scope.start_el("Tag");
            tag(one, inner)?;
        }
        scope.finish();
    }
    Ok(out)
}
fn forgotten(out: &mut String) {
    let mut writer = XmlWriter::new(out);
    writer.start_el("Hello");
}
fn forgotten_with_attribute(out: &mut String) {
    let mut writer = XmlWriter::new(out);
    writer.start_el("Hello").write_attribute("key", "foo");
    writer.start_el("Again").finish().data("x");
}
fn forgotten_later(out: &mut String, stop: bool) -> u32 {
    let mut writer = XmlWriter::new(out);
    let mut el = writer.start_el("Late");
    el.write_attribute("k", "v");
    if stop { return 1; }
    let mut scope = el.finish();
    scope.data("on");
    2
}
fn main() {
    let good = [Tag { key: "a".into(), value: None }, Tag { key: "b".into(), value: Some("2".into()) }];
    println!("{:?}", tags(&good));
    println!("{:?}", tags(&[Tag { key: "c".into(), value: Some("bad".into()) }]));
    let mut out = String::from("start ");
    forgotten(&mut out);
    forgotten_with_attribute(&mut out);
    println!("{out}");
    println!("{} {}", forgotten_later(&mut out, true), forgotten_later(&mut String::new(), false));
    println!("{out}");
}
