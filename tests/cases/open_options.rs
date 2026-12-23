//! `OpenOptions` chained and set one call at a time, over every combination it may refuse.
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;

fn attempt(path: &str, bits: u32) -> String {
    let mut options = OpenOptions::new();
    options.read(bits & 1 != 0);
    options.write(bits & 2 != 0);
    options.append(bits & 4 != 0);
    options.truncate(bits & 8 != 0).create(bits & 16 != 0);
    options.mode(0o600).custom_flags(0);
    options.create_new(bits & 32 != 0);
    match options.open(path) {
        Ok(_file) => "+".to_string(),
        Err(e) => format!("{e};"),
    }
}

pub fn run() -> String {
    let dir = format!("{}/bloodclaat-open-{}", std::env::temp_dir().display(), std::process::id());
    std::fs::create_dir_all(&dir).unwrap();
    let path = format!("{dir}/file");
    let mut out = String::new();
    for bits in 0..64u32 {
        std::fs::write(&path, "abc").unwrap();
        out.push_str(&attempt(&path, bits));
        out.push_str(&format!("{} ", std::fs::read_to_string(&path).unwrap()));
        std::fs::remove_file(&path).unwrap();
        out.push_str(&attempt(&path, bits));
        out.push_str(&format!("{} ", std::path::Path::new(&path).exists()));
        let _ = std::fs::remove_file(&path);
    }
    let mut file = OpenOptions::new().write(true).create(true).open(&path).unwrap();
    file.write_all(b"hello").unwrap();
    drop(file);
    let mut file = OpenOptions::new().read(true).append(true).open(&path).unwrap();
    file.write_all(b" world").unwrap();
    drop(file);
    let mut file = OpenOptions::new().read(true).open(&path).unwrap();
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();
    out.push_str(&text);
    std::fs::remove_dir_all(&dir).unwrap();
    out
}
