use rustix::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
use std::fs::File;
use std::io::{Read, Write};

struct Sink {
    fd: OwnedFd,
}

fn number(fd: BorrowedFd<'_>) -> bool {
    fd.as_raw_fd() > 2
}

pub fn run() -> String {
    let missing = match std::fs::metadata("/nonexistent/bloodclaat") {
        Ok(_) => "there".to_string(),
        Err(e) => format!("{e:?}"),
    };
    let path = std::env::temp_dir().join(format!("bloodclaat-fd-{}", std::process::id()));
    let mut file = File::create(&path).unwrap();
    file.write_all(b"one two").unwrap();
    drop(file);
    let sink = Sink { fd: OwnedFd::from(File::open(&path).unwrap()) };
    let mut out = format!("{} {missing} ", number(sink.fd.as_fd()));
    let other = OwnedFd::from(File::open(&path).unwrap());
    let mut file = File::from(other);
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();
    out.push_str(&text);
    std::fs::remove_file(&path).unwrap();
    out
}
