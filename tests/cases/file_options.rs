//! `File::options` and a file's creation time.
use std::fs::{self, File};
use std::io::{Read, Write};
use std::time::SystemTime;

fn files() -> std::io::Result<String> {
    let path = std::env::temp_dir().join(format!("bloodclaat-options-{}", std::process::id()));
    let mut made = File::options().write(true).create_new(true).open(&path)?;
    made.write_all(b"text")?;
    let mut text = String::new();
    File::options().read(true).open(&path)?.read_to_string(&mut text)?;
    let again = File::options().write(true).create_new(true).open(&path).map(|_| ()).map_err(|e| e.kind());
    let meta = fs::metadata(&path)?;
    let born = meta.created().map(|t| t <= SystemTime::now() && t.elapsed().is_ok_and(|d| d.as_secs() < 600)).map_err(|e| e.kind());
    fs::remove_file(&path)?;
    Ok(format!("{text} {again:?} {born:?}"))
}

pub fn run() -> String {
    files().unwrap()
}
