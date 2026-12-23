//! Time arithmetic, paths, files, the environment and io errors.
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

fn kind(k: ErrorKind) -> u32 {
    match k {
        ErrorKind::NotFound => 1,
        ErrorKind::PermissionDenied => 2,
        ErrorKind::AlreadyExists => 3,
        ErrorKind::InvalidData => 4,
        ErrorKind::Other => 5,
        _ => 0,
    }
}

fn time() {
    let mut d = Duration::from_millis(1700) + Duration::from_micros(700_005);
    d += Duration::from_nanos(7);
    let e = d - Duration::from_secs(1);
    println!("{} {} {} {}", d.as_secs(), d.subsec_nanos(), e.as_secs(), e.subsec_micros());
    println!("{} {}", d > e, e.checked_sub(d).is_none());
    println!("{}", Duration::ZERO.is_zero());
    let a = Instant::now();
    let b = Instant::now();
    println!("{} {}", b >= a, a.duration_since(b).as_secs());
    println!("{}", a.elapsed().as_secs());
    println!("{}", SystemTime::now() > SystemTime::UNIX_EPOCH);
    println!("{} {} {}", d.as_millis(), d.as_micros() as u64, Duration::from_secs(u64::MAX).as_nanos());
}

fn paths() {
    let p: PathBuf = Path::new("/tmp/a").join("b.tar.gz");
    println!("{}", p.display());
    if let Some(x) = p.extension() {
        println!("ext {}", x.len());
    }
    if let Some(up) = p.parent() {
        println!("{}", up.display());
    }
    println!("{} {}", p.is_absolute(), p.with_extension("zip").display());
    println!("{} {}", p.starts_with("/tmp//a"), p.starts_with("/tmp/a/b"));
    println!("{} {}", p.ends_with("a/b.tar.gz"), p.ends_with("gz"));
    let fd = unsafe { std::os::fd::BorrowedFd::borrow_raw(2) };
    println!("{}", std::os::fd::AsRawFd::as_raw_fd(&fd));
    println!("{}", std::process::id() > 0);
    let mut buffer: Vec<u8> = Vec::new();
    if writeln!(buffer, "n={}", 3).is_ok() && buffer.write_all(b"tail").is_ok() && buffer.flush().is_ok() {
        println!("{}", buffer.len());
    }
}

fn files(dir: &Path) {
    let deep = dir.join("x").join("y");
    if let Err(e) = std::fs::create_dir_all(&deep) {
        println!("{}", e);
    }
    let f = deep.join("f");
    if let Err(e) = std::fs::write(&f, "hello") {
        println!("{}", e);
    }
    if let Ok(s) = std::fs::read_to_string(&f) {
        println!("read {}", s);
    }
    println!("{} {} {}", f.exists(), deep.is_dir(), deep.is_file());
    for bad in [dir.join("none"), f.join("under"), deep.clone()] {
        match std::fs::read(&bad) {
            Ok(v) => println!("len {}", v.len()),
            Err(e) => println!("{} {}", kind(e.kind()), e),
        }
    }
    if let Err(e) = std::fs::create_dir(&deep) {
        println!("{} {}", kind(e.kind()), e);
    }
    if let Err(e) = std::fs::write(&f, [0xffu8, 0]) {
        println!("{}", e);
    }
    if let Err(e) = std::fs::read_to_string(&f) {
        println!("{} {}", kind(e.kind()), e);
    }
    let _ = std::fs::remove_file(&f);
    let _ = std::fs::remove_dir(&deep);
    let _ = std::fs::remove_dir(dir.join("x"));
    let _ = std::fs::remove_dir(dir);
    println!("{}", dir.exists());
}

pub fn run() -> String {
    time();
    paths();
    if let Some(home) = std::env::var_os("HOME") {
        files(&Path::new(&home).join(".bloodclaat-system-case"));
    }
    println!("{}", std::env::var("BLOODCLAAT_UNSET").is_err());
    let own = std::io::Error::other("made up");
    println!("{} {}", kind(own.kind()), own);
    let mut out = std::io::stdout().lock();
    if writeln!(out, "written {}", 4).is_ok() && out.write_all(b"raw\n").is_ok() {
        let _ = out.flush();
    }
    let _ = std::io::stderr().write_all(b"to err\n");
    String::from("end\n")
}
