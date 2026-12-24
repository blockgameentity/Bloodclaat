//@ gap: `to_string_lossy` making a `Cow` whose variant the program asks
//@ gap: a `Cow` of a `CStr` or a path whose variant the program asks
use std::borrow::Cow;
use std::ffi::{CStr, CString};

fn lent(name: &CStr) -> bool {
    matches!(name.to_string_lossy(), Cow::Borrowed(_))
}

fn owned(name: Cow<'_, CStr>) -> bool {
    matches!(name, Cow::Owned(_))
}

pub fn run() -> String {
    let text = CString::new("a").unwrap();
    format!("{} {}", lent(&text), owned(Cow::Borrowed(&text)))
}
