//! A `Box<dyn Write>` ends what it owns: a `BufWriter` writes out what it holds and its file is
//! closed, at the end of a block, by reassignment, inside a struct, on an early return and through
//! `?`. What fails while it is dropped is passed over.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

struct Sink {
    out: Box<dyn Write>,
}

struct Counted<W: Write> {
    inner: W,
    written: usize,
}

impl<W: Write> Write for Counted<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.written += bytes.len();
        self.inner.write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

fn open(path: &Path) -> Box<dyn Write> {
    Box::new(BufWriter::new(File::create(path).unwrap()))
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn block(path: &Path) {
    {
        let mut out = open(path);
        out.write_all(b"held in the buffer until the box goes").unwrap();
        println!("inside {:?}", read(path));
    }
    println!("after {:?}", read(path));
}

fn assigned(first: &Path, second: &Path) {
    let mut out = open(first);
    out.write_all(b"one").unwrap();
    out = open(second);
    println!("assigned {:?}", read(first));
    out.write_all(b"two").unwrap();
}

fn stored(path: &Path) {
    let mut sink = Sink { out: open(path) };
    writeln!(sink.out, "a field").unwrap();
}

fn wrapped(path: &Path) {
    let file = BufWriter::new(File::create(path).unwrap());
    let mut out: Box<dyn Write> = Box::new(Counted { inner: Vec::new(), written: 0 });
    out.write_all(b"in a list").unwrap();
    out = Box::new(file);
    out.write_all(b"after a writer of the program").unwrap();
}

fn early(path: &Path, stop: bool) -> std::io::Result<u32> {
    let mut out = open(path);
    out.write_all(b"early")?;
    if stop {
        return Ok(1);
    }
    out.write_all(b" and late")?;
    Ok(2)
}

fn failed(path: &Path) -> std::io::Result<()> {
    let mut out = open(path);
    out.write_all(b"written before the failure")?;
    std::fs::read_to_string("/nowhere/at/all")?;
    Ok(())
}

fn full() {
    let mut out = open(Path::new("/dev/full"));
    println!("buffered {}", out.write_all(b"lost").is_ok());
}

fn count() -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().count()
}

fn main() {
    let dir = std::env::temp_dir();
    let path = dir.join("bloodclaat_boxed_writer");
    let other = dir.join("bloodclaat_boxed_writer_two");
    let before = count();
    block(&path);
    assigned(&path, &other);
    println!("{:?}", read(&other));
    stored(&path);
    println!("{:?}", read(&path));
    wrapped(&path);
    println!("{:?}", read(&path));
    for stop in [true, false] {
        println!("{}", early(&path, stop).unwrap());
        println!("{:?}", read(&path));
    }
    println!("{}", failed(&path).is_err());
    println!("{:?}", read(&path));
    full();
    println!("fds {}", count() - before);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_file(&other).unwrap();
}
