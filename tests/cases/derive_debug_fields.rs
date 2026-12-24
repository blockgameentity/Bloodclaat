use std::convert::Infallible;

trait Speak: std::fmt::Debug {
    fn say(&self) -> u64;
}

#[derive(Debug)]
struct Seven;
impl Speak for Seven {
    fn say(&self) -> u64 {
        7
    }
}

#[derive(Debug)]
struct Holder {
    inner: Box<dyn Speak>,
}

#[derive(PartialEq, Eq, Hash)]
enum Maybe {
    Never(Infallible),
    Yes(u64),
}

pub fn run() -> String {
    let h = Holder { inner: Box::new(Seven) };
    let mut seen = std::collections::HashSet::new();
    seen.insert(Maybe::Yes(3));
    format!("{:?} {} {} {}\n", h, h.inner.say(), seen.contains(&Maybe::Yes(3)), Maybe::Yes(1) == Maybe::Yes(1))
}
