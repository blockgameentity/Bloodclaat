// The payload of an `Option` field answered as a reference, by `unwrap` or `expect`: at the end, by a `return`, in a
// branch, through a struct that borrows the one with the field.
struct Named { name: String, tags: Vec<String> }

struct Context {
    input: Option<String>,
    list: Option<Vec<String>>,
    who: Option<Named>,
    count: Option<u32>,
}

struct View<'a> { inner: &'a Context }

impl View<'_> {
    fn input(&self) -> &String { self.inner.input.as_ref().expect("an input") }
    fn who(&self) -> &Named { self.inner.who.as_ref().unwrap() }
    fn count(&self) -> &u32 { self.inner.count.as_ref().unwrap() }
}

impl Context {
    fn list(&self, own: bool) -> &Vec<String> {
        if own {
            return self.list.as_ref().expect("a list");
        }
        &self.who.as_ref().expect("a name").tags
    }
    fn text(&self, first: bool) -> &str {
        if first { self.input.as_ref().unwrap() } else { &self.who.as_ref().unwrap().name }
    }
}

fn of(c: &Context) -> &Named {
    match c.count {
        Some(0) => panic!("none"),
        _ => c.who.as_ref().expect("a name"),
    }
}

pub fn run() -> String {
    let c = Context {
        input: Some("in".to_string()),
        list: Some(vec!["a".to_string(), "b".to_string()]),
        who: Some(Named { name: "Ann".to_string(), tags: vec!["t".to_string()] }),
        count: Some(3),
    };
    let v = View { inner: &c };
    let mut out = format!("{} {} {} {:?} {:?}", v.input(), v.who().name, v.count(), c.list(true), c.list(false));
    out += &format!(" {} {} {}", c.text(true), c.text(false), of(&c).tags.len());
    out
}
