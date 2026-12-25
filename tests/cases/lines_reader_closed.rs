//! A buffered reader made for one expression that takes its `lines` is closed with the
//! statement. One kept in a local is not handled.

use std::fs::File;
use std::io::{BufRead, BufReader};

fn count() -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().count()
}

fn open() -> std::io::Result<BufReader<File>> {
    Ok(BufReader::new(File::open("/proc/meminfo")?))
}

fn once() -> std::io::Result<()> {
    let n = BufReader::new(File::open("/proc/version")?).lines().count();
    let first = BufReader::new(File::open("/proc/version")?).lines().next();
    let all: Vec<String> = open()?.lines().map_while(Result::ok).filter(|l| l.contains("Mem")).collect();
    let mut at = 0;
    for line in BufReader::new(File::open("/proc/version")?).lines().enumerate() { at += line.0 + 1; }
    let found = open()?.lines().map_while(Result::ok).find(|l| l.starts_with("MemTotal"));
    assert!(n > 0 && first.is_some() && !all.is_empty() && at > 0 && found.is_some());
    Ok(())
}

fn early() -> std::io::Result<usize> {
    let n = BufReader::new(File::open("/proc/version")?).lines().count();
    File::open("/nonexistent")?;
    Ok(n)
}

fn main() {
    assert!(early().is_err());
    let before = count();
    for _ in 0..100 {
        once().unwrap();
        let _ = early();
    }
    println!("fds {}", count() - before);
}
