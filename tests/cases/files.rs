//! Owned descriptors: closed where Rust drops them, moved, borrowed and passed on.
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, IntoRawFd, OwnedFd};
use std::path::Path;

struct Held {
    file: File,
    name: u32,
}

fn number<F: AsFd>(f: F) -> bool {
    f.as_fd().as_raw_fd() > 2
}

fn write(path: &Path, text: &str) -> std::io::Result<i32> {
    let mut f = File::create(path)?;
    f.write_all(text.as_bytes())?;
    writeln!(f, " {}", 7)?;
    f.flush()?;
    Ok(f.as_raw_fd())
}

fn read(path: &Path) -> std::io::Result<String> {
    let mut f = File::open(path)?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}

fn reuse(path: &Path) -> std::io::Result<()> {
    let first = write(path, "one")?;
    let again = write(path, "two")?;
    println!("closed {}", first == again);
    let a = File::open(path)?;
    let n = a.as_raw_fd();
    {
        let h = Held { file: a, name: 4 };
        println!("{} {}", h.name, h.file.as_raw_fd() == n);
    }
    let b = File::open(path)?;
    println!("after scope {}", b.as_raw_fd() == n);
    let raw = b.into_raw_fd();
    let c = File::open(path)?;
    println!("kept open {}", c.as_raw_fd() != raw);
    let owned = unsafe { OwnedFd::from_raw_fd(raw) };
    println!("{} {}", number(&owned), number(&c));
    println!("{:?}", owned);
    let d = File::from(owned);
    println!("{}", d.as_raw_fd() == raw);
    Ok(())
}

fn attempt(path: &Path) -> std::io::Result<()> {
    let _held = File::open(path)?;
    Ok(())
}

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("bloodclaat-files-{}", std::process::id()));
    reuse(&path)?;
    print!("{}", read(&path)?);
    if let Err(e) = attempt(Path::new("/nonexistent/x")) {
        println!("{}", e);
    }
    std::fs::remove_file(&path)?;
    Ok(())
}
