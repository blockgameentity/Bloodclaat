// A clone of a static or a constant given to what keeps it, as the metadata of an AWS client; and a range with a guard in a
// match on a byte of a part of a list, as aws-smithy-json's keys.
#[derive(Debug, Clone)]
struct Metadata { service: &'static str, version: String, tags: Vec<u8> }
static API: Metadata = Metadata { service: "sts", version: String::new(), tags: Vec::new() };
const NONE: Metadata = Metadata { service: "none", version: String::new(), tags: Vec::new() };
#[derive(Debug, Default)]
struct Layer { items: Vec<Metadata>, last: Option<Metadata> }
impl Layer {
    fn put(&mut self, item: Metadata) -> &mut Self { self.last = Some(item.clone()); self.items.push(item); self }
}

struct Settings { strict: bool }
struct Reader<'a> { input: &'a [u8], position: usize, settings: Settings }
impl<'a> Reader<'a> {
    fn key(&mut self) -> Result<(&'a [u8], bool), String> {
        let start = self.position + 1;
        self.position += 1;
        let input = self.input;
        let remaining = &input[start..];
        let mut i = 0;
        let mut escapes = false;
        let mut found = false;
        while i < remaining.len() {
            match remaining[i] {
                b'"' => { found = true; break; }
                b'\\' => { escapes = true; i += 2; }
                0..=31 if self.settings.strict => return Err("control character".into()),
                _ => i += 1,
            }
        }
        if !found { return Err("unterminated".into()); }
        self.position = start + i + 1;
        Ok((&remaining[..i], escapes))
    }
}

fn main() {
    let mut layer = Layer::default();
    layer.put(API.clone());
    layer.put(NONE.clone()).put(NONE);
    let mut own = API.clone();
    own.version.push_str("1.2");
    own.tags.push(3);
    println!("{:?} {own:?} {:?}", layer, API);
    for (text, strict) in [("\"ab\":1", true), ("\"a\\\"b\"", true), ("\"a\tb\"", true), ("\"a\tb\"", false), ("\"ab", true)] {
        let mut r = Reader { input: text.as_bytes(), position: 0, settings: Settings { strict } };
        println!("{:?} at {}", r.key(), r.position);
    }
}
