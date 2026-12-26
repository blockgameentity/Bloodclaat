//! A type whose `Deref` answers the text of a `Cow` field, in a program that asks which kind another `Cow` is, as
//! lettre's `HeaderName`: what is reached through it is the text, not the `Cow`.
use std::borrow::Cow;
use std::fmt;
use std::ops::Deref;

#[derive(Debug, Clone)]
pub struct Name(Cow<'static, str>);

impl Name {
    pub fn owned(text: String) -> Self {
        Name(Cow::Owned(text))
    }
    pub const fn fixed(text: &'static str) -> Self {
        Name(Cow::Borrowed(text))
    }
}

impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

impl PartialEq<Name> for Name {
    fn eq(&self, other: &Name) -> bool {
        self.eq_ignore_ascii_case(other)
    }
}

impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool {
        self.eq_ignore_ascii_case(other)
    }
}

pub struct Line {
    name: Name,
    text: String,
}

impl Line {
    fn new(name: Name, value: &str) -> Self {
        let text = format!("{}: {}", &*name, value);
        Line { name, text }
    }
}

fn spaced(text: &str) -> Cow<'_, str> {
    if text.contains('_') { Cow::Owned(text.replace('_', " ")) } else { Cow::Borrowed(text) }
}

fn kind(c: &Cow<'_, str>) -> &'static str {
    match c {
        Cow::Owned(_) => "owned",
        Cow::Borrowed(_) => "borrowed",
    }
}

fn main() {
    let a = Name::owned("Subject".to_string());
    let b = Name::fixed("subject");
    println!("{a} {b} {} {}", a == b, a == "To");
    println!("{} {}", a.len(), b.as_ref());
    let line = Line::new(b.clone(), "hello");
    println!("{} {}", line.text, line.name);
    for t in ["a_b", "ab"] {
        let c = spaced(t);
        println!("{} {}", c, kind(&c));
    }
}
