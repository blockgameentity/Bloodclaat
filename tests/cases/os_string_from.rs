//! `OsString` and `PathBuf` made with `into` of what lends text, which stays what it was.
use std::ffi::OsString;
use std::path::{Path, PathBuf};

fn platform() -> &'static str {
    "os"
}

pub fn run() -> String {
    let flake: Option<String> = Some(".#a".into());
    let dir = PathBuf::from("/x/y");
    let text = String::from("word");
    let mut args: Vec<OsString> = vec![platform().into(), "verb".into()];
    if let Some(flake) = &flake {
        args.push(flake.into());
    }
    args.push((&dir).into());
    args.push(dir.as_path().into());
    let mut path: PathBuf = (&text).into();
    path.push("z");
    args.extend(["--flake".into(), dir.into_os_string()]);
    let other: &Path = Path::new("p");
    let mut owned: PathBuf = other.into();
    owned.push("q");
    format!("{args:?} {path:?} {text} {flake:?} {other:?} {owned:?}")
}
