//! A program that returns an error from `main`.
use std::io;

fn read(path: &str) -> io::Result<String> {
    let text = std::fs::read_to_string(path)?;
    Ok(text)
}

fn main() -> io::Result<()> {
    println!("started");
    let text = read("there is no such file")?;
    println!("{}", text);
    Ok(())
}
