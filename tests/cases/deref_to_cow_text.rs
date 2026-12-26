// A struct over a `Cow<'static, str>` that derefs to its text, handed where a `&str` is asked for.
use std::borrow::Cow;
use std::fmt::{self, Display, Formatter};
use std::ops::Deref;

#[derive(Debug, Clone)]
struct HeaderName(Cow<'static, str>);

impl HeaderName {
    const fn new(s: &'static str) -> Self {
        HeaderName(Cow::Borrowed(s))
    }
    fn owned(s: String) -> Self {
        Self(Cow::Owned(s))
    }
}

impl Deref for HeaderName {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for HeaderName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Display for HeaderName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

impl PartialEq<HeaderName> for HeaderName {
    fn eq(&self, other: &HeaderName) -> bool {
        self.eq_ignore_ascii_case(other)
    }
}

impl PartialEq<&str> for HeaderName {
    fn eq(&self, other: &&str) -> bool {
        self.eq_ignore_ascii_case(other)
    }
}

impl PartialEq<HeaderName> for &str {
    fn eq(&self, other: &HeaderName) -> bool {
        self.eq_ignore_ascii_case(other)
    }
}

struct Value {
    name: HeaderName,
    raw: String,
}

fn encode(name: &str, value: &str, out: &mut String) {
    out.push_str(name);
    out.push('=');
    out.push_str(value);
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        let mut out = String::new();
        encode(&self.name, &self.raw, &mut out);
        write!(f, ": {out}")
    }
}

fn main() {
    let a = HeaderName::new("Subject");
    let b = HeaderName::owned("SUBJECT".to_string());
    println!("{a} {b} {} {} {}", a == b, a == "subject", "to" == b);
    println!("{} {} {}", a.len(), b.as_ref().len(), a.starts_with("Sub"));
    println!("{}", Value { name: b, raw: "x".to_string() });
}
