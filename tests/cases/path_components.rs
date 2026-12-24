//! `Path::components`, matched and compared, and `args_os`.
use std::path::{Component, Path};

fn parts(text: &str) -> String {
    let path = Path::new(text);
    let mut out = String::new();
    for part in path.components() {
        out += &match part {
            Component::RootDir => "root ".to_string(),
            Component::CurDir => "cur ".to_string(),
            Component::ParentDir => "up ".to_string(),
            Component::Normal(name) => format!("{:?} ", name),
            Component::Prefix(_) => "prefix ".to_string(),
        };
    }
    out
}

fn inside(path: &Path) -> bool {
    path.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn last_is_name(path: &Path) -> bool {
    matches!(path.components().next_back(), Some(Component::Normal(_)))
}

pub fn run() -> String {
    let mut out = String::new();
    for text in ["", ".", "..", "/", "//a//b/", "./a/./b/.", "a/../b", "/.", "../.."] {
        let path = Path::new(text);
        let all: Vec<Component> = path.components().collect();
        let names: Vec<&std::ffi::OsStr> = path.components().map(|c| c.as_os_str()).collect();
        out += &format!("{text:?}: {}| {all:?} {names:?} {} {} {}\n", parts(text), inside(path), last_is_name(path), path.components().count());
    }
    out += &format!("{}", std::env::args_os().count());
    out
}
