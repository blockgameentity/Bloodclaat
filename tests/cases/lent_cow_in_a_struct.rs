//! The text of a `Cow` lent to a struct that only reads it, the `Cow` used after, as clap's
//! `spec_vals` escapes a default value.

use std::borrow::Cow;

struct Escape<'a>(&'a str);

impl<'a> Escape<'a> {
    fn to_cow(&self) -> Cow<'a, str> {
        if self.0.contains(' ') { Cow::Owned(format!("'{}'", self.0)) } else { Cow::Borrowed(self.0) }
    }
}

pub fn run() -> String {
    let values = vec!["a".to_string(), "b c".to_string()];
    let got = values
        .iter()
        .map(|v| Cow::Borrowed(v.as_str()))
        .map(|dv| match Escape(dv.as_ref()).to_cow() {
            Cow::Borrowed(_) => dv,
            Cow::Owned(escaped) => Cow::Owned(escaped),
        })
        .collect::<Vec<_>>()
        .join(" ");
    got
}
