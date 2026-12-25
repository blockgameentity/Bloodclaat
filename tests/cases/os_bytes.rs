//! `OsStr::from_bytes` and `OsString::from_vec` and the way back, `symlink_metadata` of a path and
//! `is_separator`.
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

fn there_and_back(bytes: &[u8]) -> String {
    let name = OsStr::from_bytes(bytes);
    let owned = OsString::from_vec(bytes.to_vec());
    let back = owned.clone().into_vec();
    format!("{name:?} {} {:?} {:?}", name.len(), name.as_bytes(), back)
}

fn split(name: &OsStr, at: usize) -> (&OsStr, &OsStr) {
    let (first, rest) = name.as_encoded_bytes().split_at(at);
    // SAFETY: both halves are bytes of `name`, cut between two characters.
    unsafe { (OsStr::from_encoded_bytes_unchecked(first), OsStr::from_encoded_bytes_unchecked(rest)) }
}

fn refused(dir: &Path) -> String {
    let name = OsStr::from_bytes(b"a\0b");
    match fs::write(dir.join(name), "x") {
        Ok(()) => "made".to_string(),
        Err(e) => format!("{:?} {e}", e.kind()),
    }
}

pub fn run() -> String {
    let mut out = format!("{}; {}; {}", there_and_back(b"abc"), there_and_back(b""), there_and_back("é\t\"x".as_bytes()));
    out += &format!("; {:?}", split(OsStr::new("--né=1"), 5));
    let dir = PathBuf::from(format!("/tmp/bloodclaat-os-bytes-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    out += &format!("; {}", refused(&dir));
    let link = dir.join("link");
    std::os::unix::fs::symlink("nowhere", &link).unwrap();
    out += &format!("; {}", link.symlink_metadata().is_ok_and(|m| !m.is_dir() && m.is_symlink()));
    out += &format!(" {} {}", link.metadata().is_ok(), dir.join("none").symlink_metadata().is_err());
    for c in ['/', '\\', 'a'] {
        out += &format!(" {}", std::path::is_separator(c));
    }
    fs::remove_dir_all(&dir).unwrap();
    out
}
