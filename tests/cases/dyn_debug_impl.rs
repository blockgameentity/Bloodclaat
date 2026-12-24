// `impl Debug for dyn Trait` by hand, which hands the formatter to a method of the trait.
use std::fmt::{self, Debug, Display, Formatter, Write};
use std::sync::Arc;

trait Data: Send + Sync {
    fn event(&self) -> u32;
    fn debug(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("Data")
    }
}

impl Debug for dyn Data {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.debug(f)
    }
}

trait Named {
    fn len(&self) -> usize;
    fn title(&self, f: &mut Formatter<'_>) -> fmt::Result;
}

impl Display for dyn Named {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.title(f)
    }
}

struct Plain;
struct Numbered(u32);

impl Data for Plain {
    fn event(&self) -> u32 {
        0
    }
}

impl Data for Numbered {
    fn event(&self) -> u32 {
        self.0
    }
    fn debug(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Numbered {}", self.0)
    }
}

impl Named for Numbered {
    fn len(&self) -> usize {
        1
    }
    fn title(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "no. {}", self.0)
    }
}

#[derive(Debug)]
struct Proxy {
    id: u32,
    data: Option<Arc<dyn Data>>,
}

pub fn run() -> String {
    let mut out = String::new();
    let all = [
        Proxy { id: 1, data: None },
        Proxy { id: 2, data: Some(Arc::new(Plain)) },
        Proxy { id: 3, data: Some(Arc::new(Numbered(7))) },
    ];
    for p in &all {
        let sent = p.data.as_ref().map_or(9, |d| d.event());
        writeln!(out, "{} {sent} {p:?}", p.id).unwrap();
    }
    writeln!(out, "{all:#?}").unwrap();
    let named: Box<dyn Named> = Box::new(Numbered(4));
    writeln!(out, "{named} {}", named.len()).unwrap();
    out
}
