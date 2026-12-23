//! `OsStr` and `OsString` as text, functions that copy text passed as values, and `Copy` errors.
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fmt::Display;

#[derive(Debug)]
struct Flag<'a> {
    name: &'a OsStr,
    value: OsString,
}

fn shown<T: Display>(x: T) -> String {
    x.to_string()
}

fn text() -> String {
    let name = OsStr::new("--é'\"\n");
    let mut value = OsString::new();
    value.push("a");
    value.push(OsStr::new("b"));
    let f = Flag { name, value: value.clone() };
    format!(
        "{f:?} {:?} {} {:?} {:?} {}",
        name.to_str(),
        name.to_string_lossy(),
        value.clone().into_string(),
        value.as_os_str(),
        name.len()
    )
}

fn values() -> String {
    let words = ["a", "b"];
    let owned: Vec<String> = words.iter().map(ToString::to_string).collect();
    let numbers: Vec<String> = [1u32, 2].iter().map(ToString::to_string).collect();
    let cows: Option<Cow<str>> = Some("c").map(Cow::Borrowed);
    format!("{owned:?} {numbers:?} {cows:?} {} {}", shown(7), shown("x"))
}

fn errors() -> String {
    let small: Result<u8, _> = u8::try_from(300u32);
    let first = small.unwrap_err();
    let text = std::str::from_utf8(&[0xff]);
    let bad = text.unwrap_err();
    format!("{small:?} {first} {text:?} {bad} {}", small.is_err())
}

pub fn run() -> String {
    format!("{}\n{}\n{}\n", text(), values(), errors())
}
