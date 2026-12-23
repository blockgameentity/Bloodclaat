//! Borrowed text of a list element, handed out of an `Option`.
use std::ffi::{OsStr, OsString};

struct Args {
    items: Vec<OsString>,
    names: Vec<String>,
}

impl Args {
    fn peek_os(&self, at: usize) -> Option<&OsStr> {
        self.items.get(at).map(|s| s.as_os_str())
    }
    fn name(&self, at: usize) -> Option<&str> {
        self.names.get(at).map(|s| s.as_str())
    }
    fn first(&self) -> Option<&str> {
        self.names.first().map(String::as_str)
    }
}

pub fn run() -> String {
    let a = Args { items: vec![OsString::from("a")], names: vec![String::from("b")] };
    format!("{:?} {:?} {:?} {:?}\n", a.peek_os(0), a.peek_os(1), a.name(0), a.first())
}
