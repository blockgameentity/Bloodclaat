//! An `impl IntoIterator` parameter of `impl Into<_>` items, walked into an `impl<I, T> From<I>`
//! whose `T` only `I: Iterator<Item = T>` names, as clap_lex's `RawArgs::new`.
use std::ffi::OsString;

struct RawArgs {
    items: Vec<OsString>,
}

impl RawArgs {
    fn new(iter: impl IntoIterator<Item = impl Into<OsString>>) -> Self {
        let iter = iter.into_iter();
        Self::from(iter)
    }
}

impl<I, T> From<I> for RawArgs
where
    I: Iterator<Item = T>,
    T: Into<OsString>,
{
    fn from(val: I) -> Self {
        Self { items: val.map(|x| x.into()).collect() }
    }
}

fn shown(a: &RawArgs) -> String {
    a.items.iter().map(|s| s.to_string_lossy().into_owned()).collect::<Vec<_>>().join(",")
}

pub fn run() -> String {
    let words = vec!["bin".to_string(), "add".to_string()];
    let owned = RawArgs::new(words.clone());
    let lent = RawArgs::new(["bin", "--help"]);
    format!("{} {}", shown(&owned), shown(&lent))
}
