//@ gap: second implementation of Arg for str
// A trait with a plain method beside a generic one, as rustix's `Arg`: its second impl for what Blood has
// as one type stays a gap, and what is written of the first has to pass the check.
use std::borrow::Cow;

trait Arg {
    fn text(&self) -> Option<&str>;
    fn lossy(&self) -> Cow<'_, str>;
    fn with<T, F: FnOnce(&str) -> T>(self, f: F) -> T
    where
        Self: Sized;
}

impl Arg for String {
    fn text(&self) -> Option<&str> {
        Some(self)
    }
    fn lossy(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
    fn with<T, F: FnOnce(&str) -> T>(self, f: F) -> T {
        f(&self)
    }
}

impl Arg for Box<str> {
    fn text(&self) -> Option<&str> {
        None
    }
    fn lossy(&self) -> Cow<'_, str> {
        Cow::Owned(format!("boxed {self}"))
    }
    fn with<T, F: FnOnce(&str) -> T>(self, f: F) -> T {
        f(&format!("boxed {self}"))
    }
}

pub fn run() -> String {
    let name = "a".to_string();
    format!("{:?} {} {}", name.text(), name.lossy(), name.clone().with(|s| s.len()))
}
