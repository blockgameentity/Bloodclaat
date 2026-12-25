//! `dyn io::Read`: a file, a cursor and a reader of the program behind one function, the position
//! moving in the caller's reader, and boxed readers that close their files once.
use std::fs::File;
use std::io::{Cursor, Read};

/// Gives three bytes at a time and fails half way.
struct Failing {
    left: u8,
}

impl Read for Failing {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.left <= 3 {
            return Err(std::io::Error::new(std::io::ErrorKind::Other, "gone"));
        }
        let n = buf.len().min(3);
        for (i, b) in buf.iter_mut().take(n).enumerate() {
            *b = b'a' + i as u8;
        }
        self.left -= n as u8;
        Ok(n)
    }
}

fn head(r: &mut dyn Read) -> String {
    let mut four = [0u8; 4];
    match r.read_exact(&mut four) {
        Ok(()) => String::from_utf8_lossy(&four).into_owned(),
        Err(e) => format!("!{e}"),
    }
}

fn rest(r: &mut dyn Read) -> String {
    let mut all = String::new();
    match r.read_to_string(&mut all) {
        Ok(n) => format!("{n}:{all}"),
        Err(e) => format!("!{e}:{all}"),
    }
}

fn open_files() -> usize {
    std::fs::read_dir("/proc/self/fd").map(|d| d.count()).unwrap_or(0)
}

fn boxed(path: &str) -> Vec<Box<dyn Read + Send>> {
    let mut all: Vec<Box<dyn Read + Send>> = Vec::new();
    all.push(Box::new(File::open(path).expect("open")));
    all.push(Box::new(Cursor::new(b"in memory".to_vec())));
    all
}

pub fn run() -> String {
    let path = std::env::temp_dir().join(format!("bloodclaat-dyn-read-{}", std::process::id()));
    let path = path.to_string_lossy().into_owned();
    std::fs::write(&path, "0123456789").expect("write");
    let mut out = Vec::new();
    let before = open_files();
    {
        let mut file = File::open(&path).expect("open");
        out.push(head(&mut file));
        out.push(rest(&mut file));
        let mut cursor = Cursor::new(b"abcdefg".to_vec());
        out.push(head(&mut cursor));
        out.push(rest(&mut cursor));
        let mut failing = Failing { left: 9 };
        out.push(head(&mut failing));
        out.push(rest(&mut failing));
        out.push(head(&mut failing));
    }
    out.push(format!("lent {}", open_files() - before));
    {
        let mut readers = boxed(&path);
        out.push(format!("held {}", open_files() - before));
        for r in readers.iter_mut() {
            out.push(head(r.as_mut()));
            let mut left = Vec::new();
            let n = r.read_to_end(&mut left).expect("read");
            out.push(format!("{n}"));
        }
    }
    out.push(format!("after {}", open_files() - before));
    std::fs::remove_file(&path).expect("remove");
    out.join("\n")
}
