//! Whether anything is left of a file, asked by reading one byte of it into an array written in the call.

use std::io::{Read, Write};

fn more(path: &str, skip: usize) -> std::io::Result<usize> {
    let mut file = std::fs::File::open(path)?;
    let mut head = vec![0u8; skip];
    file.read_exact(&mut head)?;
    file.take(1).read(&mut [0u8; 1])
}

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("array_temporary_read");
    let path = path.to_str().unwrap_or("x");
    std::fs::File::create(path)?.write_all(b"ab")?;
    println!("{} {}", more(path, 1)?, more(path, 2)?);
    std::fs::remove_file(path)
}
