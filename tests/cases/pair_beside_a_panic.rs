//! A pair with a reference in it, taken apart from a `match` whose other arms only panic.
#[derive(Debug, Clone)]
struct Message { name: String }
#[derive(Debug, Clone)]
struct Enum { name: String }
enum Found<'a> { Message(&'a Message), Enum(&'a Enum) }
struct File { messages: Vec<Message>, enums: Vec<Enum> }
fn find<'a>(f: &'a File, name: &str) -> Option<(String, Found<'a>)> {
    if let Some(m) = f.messages.iter().find(|m| m.name == name) { return Some(("m".to_string(), Found::Message(m))); }
    f.enums.iter().find(|m| m.name == name).map(|e| ("e".to_string(), Found::Enum(e)))
}
struct Made { name: String }
impl Made {
    fn new(f: &File, name: &str) -> Made {
        let (_path, _m) = match find(f, name) {
            Some((path, Found::Message(m))) => (path, m),
            Some((_, Found::Enum(_))) => panic!("not a message"),
            None => panic!("not found"),
        };
        Made { name: name.to_string() }
    }
}
fn main() {
    let f = File { messages: vec![Message { name: "a".to_string() }], enums: vec![Enum { name: "b".to_string() }] };
    println!("{}", Made::new(&f, "a").name);
    if let Some((p, Found::Enum(e))) = find(&f, "b") { println!("{p} {}", e.name); }
}
