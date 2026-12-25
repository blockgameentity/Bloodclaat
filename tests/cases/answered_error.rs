//! A write whose answer is matched with a guard, the error looked at and then handed on.

use std::io::{ErrorKind, Write};

struct Sink {
    out: std::io::BufWriter<std::fs::File>,
    written: usize,
    poisoned: bool,
}

impl Sink {
    fn push(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self.out.write(bytes) {
            Ok(written) if written <= bytes.len() => {
                self.written += written;
                Ok(written)
            }
            Ok(_) => {
                self.poisoned = true;
                Err(std::io::Error::other("more than was given"))
            }
            Err(error) => {
                if error.kind() != ErrorKind::Interrupted {
                    self.poisoned = true;
                }
                Err(error)
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("answered_error");
    let mut sink = Sink { out: std::io::BufWriter::new(std::fs::File::create(&path)?), written: 0, poisoned: false };
    let first = sink.push(b"abc")?;
    println!("{first} {} {}", sink.written, sink.poisoned);
    std::fs::remove_file(path)
}
