use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Hash {
    a: u64,
}

fn resolve(p: &str) -> Result<PathBuf, String> {
    Ok(PathBuf::from(p))
}

fn within(path: &str, root: &str) -> Result<bool, String> {
    Ok(resolve(path)?.starts_with(resolve(root)?))
}

pub fn run() -> String {
    let x = Hash { a: 1 };
    let y = Hash { a: 2 };
    format!("{} {:?} {:?} {:?}", x < y, x, within("/a/b", "/a"), within("/ab", "/a"))
}
