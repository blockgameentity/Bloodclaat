//! A buffered reader made only for the chain a `for` walks is closed with the loop, however it
//! is left.

use std::fs::File;
use std::io::{BufRead, BufReader};

fn count() -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().count()
}

fn all() {
    for line in BufReader::new(File::open("/proc/version").unwrap()).lines() {
        println!("{}", line.unwrap().len() > 0);
    }
}

fn broken() {
    for line in BufReader::new(File::open("/proc/meminfo").unwrap()).lines().map_while(Result::ok) {
        if !line.is_empty() {
            break;
        }
    }
}

fn failed() -> Result<(), String> {
    for line in BufReader::new(File::open("/proc/meminfo").unwrap()).lines() {
        line.map_err(|e| e.to_string()).and_then(|l| l.parse::<u32>().map_err(|e| e.to_string()))?;
    }
    Ok(())
}

fn main() {
    let before = count();
    all();
    for _ in 0..50 {
        broken();
        assert!(failed().is_err());
    }
    println!("fds {}", count() - before);
}
