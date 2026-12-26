// Functions over `impl AsRef<Path>` that hand it to `std::fs` as it is.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn read(p: impl AsRef<Path>) -> std::io::Result<usize> {
    Ok(fs::read(p)?.len())
}

fn there(p: impl AsRef<Path>) -> bool {
    fs::metadata(p).and_then(|m| m.modified()).is_ok()
}

fn folder(name: &str) -> Result<PathBuf, String> {
    if name.is_empty() { Err("no name".to_string()) } else { Ok(name.into()) }
}

fn told(name: &str) -> Result<String, String> {
    let out = Command::new("sh")
        .args(["-c", "echo $WHERE"])
        .env("WHERE", folder(name)?)
        .output()
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

struct Paths(Vec<Result<PathBuf, String>>);

impl Iterator for Paths {
    type Item = Result<PathBuf, String>;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop()
    }
}

fn main() {
    let dir = std::env::temp_dir().join(format!("file-of-generic-path-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let one = dir.join("one");
    fs::write(&one, b"hello").unwrap();
    println!("{:?}", read(&one).ok());
    println!("{:?}", read(one.to_str().unwrap()).ok());
    println!("{:?}", read(one.to_string_lossy().into_owned()).ok());
    println!("{:?}", read(dir.join("two")).is_err());
    println!("{} {}", there(&one), there(dir.join("two")));
    println!("{:?} {:?}", told("/a/b"), told(""));
    let found: Vec<Result<PathBuf, String>> = vec![Ok(one.clone()), Err("lost".into()), Ok(one.clone())];
    println!("{}", Paths(found.clone()).flatten().all(|p| fs::read_to_string(p).is_ok_and(|v| v.lines().count() <= 1)));
    println!("{}", found.into_iter().flatten().all(|p| fs::read_to_string(p).is_ok_and(|v| v.lines().count() <= 1)));
    fs::remove_dir_all(&dir).unwrap();
}
