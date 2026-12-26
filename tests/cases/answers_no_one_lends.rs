//! Answers of `&T` that no parameter lends in Blood's eyes, as regex-automata's getters.
#[derive(Clone, Debug, PartialEq)]
enum Tree {
    Leaf(String),
    Group(Box<Tree>),
    Both(Vec<Tree>),
}

fn unwrapped(mut t: &Tree) -> &Tree {
    while let Tree::Group(inner) = t {
        t = inner;
    }
    t
}

#[derive(Clone, Debug)]
struct Engine {
    limit: usize,
    name: String,
}

struct Holder(Option<Engine>);

impl Holder {
    fn get(&self, input: &str) -> Option<&Engine> {
        let engine = self.0.as_ref()?;
        if input.len() > engine.limit {
            return None;
        }
        Some(engine)
    }

    fn whatever(&self, _input: &str) -> Option<&Engine> {
        let engine = self.0.as_ref()?;
        Some(engine)
    }
}

struct Never(());

impl Never {
    fn engine(&self) -> &Engine {
        let _ = self.0;
        unreachable!()
    }
}

#[derive(Clone)]
struct Config {
    pre: Option<Option<Engine>>,
}

impl Config {
    fn prefilter(&self) -> Option<&Engine> {
        self.pre.as_ref().unwrap_or(&None).as_ref()
    }
}

struct Input<'h> {
    haystack: &'h [u8],
    end: usize,
}

impl<'h> Input<'h> {
    fn new<H: ?Sized + AsRef<[u8]>>(haystack: &'h H) -> Input<'h> {
        let haystack = haystack.as_ref();
        Input { haystack, end: haystack.len() }
    }
}

fn main() {
    let t = Tree::Group(Box::new(Tree::Group(Box::new(Tree::Leaf("a".to_string())))));
    println!("{:?} {:?}", unwrapped(&t), unwrapped(&Tree::Both(vec![t.clone()])));
    let h = Holder(Some(Engine { limit: 3, name: "short".to_string() }));
    println!("{:?} {:?}", h.get("abc"), h.get("abcd").map(|e| e.limit));
    if let Some(e) = h.whatever("") {
        println!("{}", e.name);
    }
    println!("{}", Holder(None).get("").is_none());
    if h.0.is_none() {
        println!("{:?}", Never(()).engine());
    }
    let c = Config { pre: Some(Some(Engine { limit: 1, name: "p".to_string() })) };
    println!("{:?} {:?}", c.prefilter(), Config { pre: None }.prefilter().is_some());
    let text = String::from("hay");
    let i = Input::new(&text);
    let j = Input::new("stack");
    let k = Input::new(&b"bytes"[..]);
    println!("{} {} {} {:?}", i.end, j.end, k.end, &j.haystack[..k.end - 3]);
}
