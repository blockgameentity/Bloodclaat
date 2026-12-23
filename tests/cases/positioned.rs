//! Reads and writes at an offset, absolute paths and what is a terminal.
use std::fs::OpenOptions;
use std::io::{IsTerminal, Read};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

pub fn run() -> String {
    let dir = format!("{}/bloodclaat-at-{}", std::env::temp_dir().display(), std::process::id());
    std::fs::create_dir_all(&dir).unwrap();
    let path = format!("{dir}/file");
    let mut file = OpenOptions::new().read(true).write(true).create(true).open(&path).unwrap();
    file.write_all_at(b"0123456789", 0).unwrap();
    file.write_all_at(b"ab", 4).unwrap();
    let mut some = [0u8; 4];
    file.read_exact_at(&mut some, 3).unwrap();
    let mut out = format!("{some:?} {:?} ", file.read_at(&mut some, 8));
    out.push_str(&format!("{:?} {:?} ", file.write_at(b"z", 12), file.read_exact_at(&mut some, 11).map_err(|e| e.to_string())));
    let mut all = Vec::new();
    file.read_to_end(&mut all).unwrap();
    out.push_str(&format!("{all:?} {} ", file.is_terminal()));
    for p in ["/a//b/./c/../d/", "//x", "///x", "/", "rel/./x", "."] {
        let full = std::path::absolute(p).unwrap();
        let here = std::env::current_dir().unwrap();
        let text = full.display().to_string();
        out.push_str(&format!("{} ", text.replace(&here.display().to_string(), "HERE")));
    }
    out.push_str(&format!("{:?} ", std::path::absolute("").map_err(|e| e.to_string())));
    let boxed = PathBuf::from("/q").into_boxed_path();
    out.push_str(&format!("{}", Path::new("/q") == &*boxed));
    std::fs::remove_dir_all(&dir).unwrap();
    out
}
