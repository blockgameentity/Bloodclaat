//! A conversion or a `Box::new` handed to `map`, which keeps what it is given.

use std::fs::File;
use std::os::fd::OwnedFd;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn boxed(found: Option<Noisy>) -> u32 {
    let got = found.map(Box::new);
    println!("boxed");
    match got {
        Some(n) => n.0,
        None => 0,
    }
}

fn opened() -> Result<u64, std::io::Error> {
    let fd: Result<OwnedFd, std::io::Error> = File::open("/dev/null").map(OwnedFd::from);
    let file = fd.map(File::from)?;
    let meta = file.metadata()?;
    Ok(meta.len())
}

pub fn run() -> String {
    let a = boxed(Some(Noisy(1)));
    let b = boxed(None);
    let c = opened().unwrap_or(99);
    format!("{a} {b} {c}")
}
