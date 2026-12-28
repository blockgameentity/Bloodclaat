// A codec whose readers each keep the bytes they are given, asked for as a `dyn` by a blanket, as aws-smithy's `DynCodec`: one
// reader also has the settings shared, a text that may be there already and a schema that works something out once.
use std::borrow::Cow;
use std::sync::{Arc, OnceLock};

struct Schema { name: &'static str, upper: OnceLock<String> }
impl Schema { fn upper(&self) -> &str { self.upper.get_or_init(|| self.name.to_uppercase()) } }
static DOCUMENT: Schema = Schema { name: "document", upper: OnceLock::new() };

trait Read { fn next(&mut self) -> Option<u8>; fn told(&self) -> String; fn all(&mut self, each: &mut dyn FnMut(&mut dyn Read)); }
trait Codec { type Reader<'a>: Read + 'a; fn reader<'a>(&self, input: &'a [u8]) -> Self::Reader<'a>; }
trait DynCodec { fn reader<'a>(&self, input: &'a [u8]) -> Box<dyn Read + 'a>; }
impl<C> DynCodec for C where C: Codec {
    fn reader<'a>(&self, input: &'a [u8]) -> Box<dyn Read + 'a> { Box::new(<C as Codec>::reader(self, input)) }
}

#[derive(Debug, Clone)]
struct Settings { step: usize }
struct Xml { settings: Arc<Settings> }
struct XmlReader<'a> { input: &'a [u8], text: Option<Cow<'a, str>>, settings: Arc<Settings>, schema: Option<&'static Schema> }
impl<'a> XmlReader<'a> { fn new(input: &'a [u8], settings: Arc<Settings>) -> Self { XmlReader { input, text: None, settings, schema: None } } }
impl<'a> Read for XmlReader<'a> {
    fn all(&mut self, each: &mut dyn FnMut(&mut dyn Read)) { while !self.told().ends_with("done") { each(self); } }
    fn next(&mut self) -> Option<u8> {
        let first = *self.input.first()?;
        self.input = &self.input[self.settings.step.min(self.input.len())..];
        self.text = Some(Cow::Owned(format!("<{first}>")));
        self.schema = Some(&DOCUMENT);
        Some(first)
    }
    fn told(&self) -> String { format!("xml {:?} {} {:?}{}", self.text, self.input.len(), self.schema.map(|s| s.upper().to_string()), if self.input.is_empty() { " done" } else { "" }) }
}
impl Codec for Xml { type Reader<'a> = XmlReader<'a>; fn reader<'a>(&self, input: &'a [u8]) -> XmlReader<'a> { XmlReader::new(input, self.settings.clone()) } }

struct Json;
struct JsonReader<'a> { input: &'a [u8], at: usize }
impl<'a> Read for JsonReader<'a> {
    fn all(&mut self, each: &mut dyn FnMut(&mut dyn Read)) { while !self.told().ends_with("done") { each(self); } }
    fn next(&mut self) -> Option<u8> { self.at += 1; self.input.get(self.at - 1).copied() }
    fn told(&self) -> String { format!("json {}{}", self.at, if self.at >= self.input.len() { " done" } else { "" }) }
}
impl Codec for Json { type Reader<'a> = JsonReader<'a>; fn reader<'a>(&self, input: &'a [u8]) -> JsonReader<'a> { JsonReader { input, at: 0 } } }

fn main() {
    let codecs: Vec<Arc<dyn DynCodec>> = vec![Arc::new(Xml { settings: Arc::new(Settings { step: 2 }) }), Arc::new(Json)];
    let bytes = vec![1u8, 2, 3, 4, 5];
    for codec in &codecs {
        let mut one = codec.reader(&bytes);
        let mut two = codec.reader(&bytes[3..]);
        println!("{:?} {:?} {:?}", one.next(), one.next(), two.next());
        println!("{} | {}", one.told(), two.told());
        let mut seen = Vec::new();
        two.all(&mut |r| seen.push(r.next()));
        println!("{seen:?} {}", two.told());
    }
}
