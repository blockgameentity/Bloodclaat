use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

fn write(path: &str) -> std::io::Result<()> {
    let file = File::create(path)?;
    let mut w = BufWriter::with_capacity(16, file);
    for i in 0..8 {
        writeln!(w, "line {i}")?;
    }
    w.flush()
}

fn seen(path: &str) -> u64 {
    std::fs::metadata(path).unwrap().len()
}

fn steps(path: &str, stop: bool) -> std::io::Result<()> {
    let mut w = BufWriter::with_capacity(8, File::create(path)?);
    w.write_all(b"abcd")?;
    println!("{}", seen(path));
    w.write_all(b"efghi")?;
    println!("{}", seen(path));
    if stop {
        return Ok(());
    }
    w.write_all(b"0123456789")?;
    println!("{}", seen(path));
    File::open("/nonexistent/x")?;
    Ok(())
}

fn main() {
    let path = std::env::temp_dir().join("bloodclaat_capacity");
    let path = path.to_string_lossy().into_owned();
    write(&path).unwrap();
    let file = File::open(&path).unwrap();
    let r = BufReader::with_capacity(8, file);
    for line in r.lines() {
        println!("{}", line.unwrap());
    }
    println!("{}", steps(&path, true).is_ok());
    println!("{}", seen(&path));
    println!("{}", steps(&path, false).is_ok());
    println!("{}", seen(&path));
    std::fs::remove_file(&path).unwrap();
}
