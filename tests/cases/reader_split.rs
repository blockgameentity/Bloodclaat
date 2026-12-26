//! `split` on a buffered reader over a file: each piece without its stop byte, in a `for`, a chain
//! and taken by value, and the file is closed afterwards.

use std::fs::File;
use std::io::{BufRead, BufReader};

fn count() -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().count()
}

fn once(path: &std::path::Path) -> std::io::Result<()> {
    for part in BufReader::new(File::open(path)?).split(b'\n') {
        let Ok(part) = part else { break };
        println!("[{}] {}", String::from_utf8_lossy(&part), part.len());
    }
    let n = BufReader::new(File::open(path)?).split(b',').count();
    let all: Vec<Vec<u8>> = BufReader::new(File::open(path)?).split(b',').map_while(Result::ok).collect();
    let first = BufReader::new(File::open(path)?).split(b'z').next();
    println!("{n} {all:?} {}", first.is_some());
    Ok(())
}

fn main() {
    let path = std::env::temp_dir().join(format!("reader_split_{}", std::process::id()));
    std::fs::write(&path, b"a,b\n\nc,d,\nlast").unwrap();
    let before = count();
    once(&path).unwrap();
    println!("fds {}", count() - before);
    std::fs::remove_file(&path).unwrap();
}
