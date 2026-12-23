//! `Duration` as `{:?}` shows it, thread ids, parallelism, file positions and `io::Error` as text.
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::time::Duration;

fn durations() {
    for n in [0, 7, 1_000, 1_500, 999_999, 1_000_000, 1_234_567, 999_999_999, 1_000_000_000, 61_000_000_001, 1_999_999_999] {
        let d = Duration::from_nanos(n);
        println!("{:?} {:.0?} {:.2?} [{:12?}] [{:>12.1?}]", d, d, d, d, d);
    }
    let a = Duration::from_millis(5);
    let b = Duration::from_micros(5001);
    println!("{:?} {:?} {:+?}", a.min(b), a.max(b), a);
}

fn threads() {
    let id = std::thread::current().id();
    println!("{:?} {}", id, id == std::thread::current().id());
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
    println!("{}", n);
}

fn files(path: &std::path::Path) -> std::io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(b"0123456789")?;
    println!("{}", f.stream_position()?);
    let mut f = File::open(path)?;
    println!("{}", f.seek(SeekFrom::Start(3))?);
    let mut four = [0u8; 4];
    f.read_exact(&mut four)?;
    println!("{} {}", four[0], four[3]);
    println!("{}", f.seek(SeekFrom::Current(-2))?);
    println!("{}", f.seek(SeekFrom::End(-1))?);
    if let Err(e) = f.read_exact(&mut four) {
        println!("{}", e.to_string());
    }
    f.rewind()?;
    println!("{}", f.stream_position()?);
    Ok(())
}

fn main() {
    durations();
    threads();
    let path = std::env::temp_dir().join(format!("bloodclaat-seek-{}", std::process::id()));
    if let Err(e) = files(&path) {
        println!("{}", e);
    }
    if std::fs::remove_file(&path).is_err() {
        println!("left behind");
    }
}
