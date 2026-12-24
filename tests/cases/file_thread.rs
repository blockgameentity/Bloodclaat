//! A thread that owns a `File`, or what holds one, changes it and ends it.
use std::fs::File;
use std::io::Write;
use std::thread;

struct Log {
    file: File,
    lines: u32,
}

pub fn run() -> String {
    let path = std::env::temp_dir().join("bloodclaat_thread_file");
    let mut file = File::create(&path).unwrap();
    let writer = thread::spawn(move || {
        file.write_all(b"from the thread\n").unwrap();
    });
    writer.join().unwrap();
    let mut out = std::fs::read_to_string(&path).unwrap();

    let mut log = Log { file: File::create(&path).unwrap(), lines: 0 };
    let writer = thread::spawn(move || {
        log.file.write_all(b"from a struct\n").unwrap();
        log.lines += 1;
        log.lines
    });
    out += &format!("{}\n", writer.join().unwrap());
    out += &std::fs::read_to_string(&path).unwrap();

    let mut files = vec![File::create(&path).unwrap()];
    let writer = thread::spawn(move || {
        files[0].write_all(b"from a list\n").unwrap();
        files.len()
    });
    out += &format!("{}\n", writer.join().unwrap());
    out += &std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    out
}
