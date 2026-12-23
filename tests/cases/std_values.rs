use std::borrow::Cow;
use std::fmt::Write;

fn texts(v: &[u32]) -> Vec<String> {
    v.iter().map(ToString::to_string).collect()
}

fn owned(v: Option<&str>) -> Option<Cow<'_, str>> {
    v.map(Cow::Borrowed)
}

fn made(v: Option<String>) -> Option<Cow<'static, str>> {
    v.map(Cow::Owned)
}

fn same(v: Option<&str>) -> Option<String> {
    v.map(ToString::to_string)
}

pub fn run() -> String {
    let mut out = String::new();
    let t = texts(&[1, 20]);
    writeln!(out, "{} {}{}", t.len(), t[0], t[1]).unwrap();
    writeln!(out, "{}", owned(Some("a")).unwrap()).unwrap();
    writeln!(out, "{}", made(Some("b".into())).unwrap()).unwrap();
    writeln!(out, "{} {}", same(Some("c")).unwrap(), same(None).is_none()).unwrap();
    out
}
