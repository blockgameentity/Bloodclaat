// The first of a walk over lists of lists, answered as a borrow, as clap's MatchedArg::first. It is
// a value of its own: the walk lends from a local of its loop.
#[derive(Clone, Debug)]
struct Val {
    text: String,
    at: u64,
}

struct Matched {
    vals: Vec<Vec<Val>>,
}

impl Matched {
    fn flat(&self) -> impl Iterator<Item = &Val> {
        self.vals.iter().flatten()
    }

    fn first(&self) -> Option<&Val> {
        self.flat().next()
    }

    fn copy_of_first(&self) -> Option<Val> {
        self.flat().cloned().next()
    }

    fn named(&self, text: &str) -> Option<&Val> {
        self.flat().find(|v| v.text == text)
    }
}

fn main() {
    let v = |text: &str, at| Val { text: text.to_string(), at };
    let m = Matched { vals: vec![Vec::new(), vec![v("a", 1), v("b", 2)], vec![v("c", 3)]] };
    println!("{:?}", m.copy_of_first());
    if let Some(first) = m.first() {
        println!("{} {}", first.text, first.at);
    }
    println!("{:?} {:?}", m.named("c"), m.named("d"));
    println!("{}", Matched { vals: Vec::new() }.first().is_none());
}
