//! Lent or made text joined, as clap's `HelpTemplate::spec_vals` joins the escaped default values.

use std::borrow::Cow;

fn quoted(value: &str) -> Cow<'_, str> {
    if value.contains(' ') { Cow::Owned(format!("'{value}'")) } else { Cow::Borrowed(value) }
}

pub fn run() -> String {
    let values = vec!["a".to_string(), "b c".to_string(), "d".to_string()];
    let got = values.iter().map(|v| quoted(v)).collect::<Vec<_>>().join(" ");
    let none: Vec<Cow<str>> = Vec::new();
    let owned = values.iter().filter(|v| matches!(quoted(v), Cow::Owned(_))).count();
    format!("{got};{};{owned}", none.join(","))
}
