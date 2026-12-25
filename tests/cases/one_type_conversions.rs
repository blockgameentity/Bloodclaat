//! One type converted to several that are one here, `String`, `OsString` and `PathBuf`, and on to
//! bytes, as clap's `Str`.
use std::ffi::OsString;
use std::path::PathBuf;

struct Name(String);

impl From<Name> for String {
    fn from(name: Name) -> Self {
        name.0
    }
}

impl From<Name> for Vec<u8> {
    fn from(name: Name) -> Self {
        String::from(name).into()
    }
}

impl From<Name> for OsString {
    fn from(name: Name) -> Self {
        format!("os-{}", name.0).into()
    }
}

impl From<Name> for PathBuf {
    fn from(name: Name) -> Self {
        format!("path-{}", name.0).into()
    }
}

pub fn run() -> String {
    let text: String = Name("a".to_string()).into();
    let bytes: Vec<u8> = Name("b".to_string()).into();
    let os = OsString::from(Name("c".to_string()));
    let path: PathBuf = Name("d".to_string()).into();
    format!("{text} {bytes:?} {os:?} {path:?}")
}
