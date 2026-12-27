// An `io::Error` made of an error of the program, one of std's or a text: it reads and shows as that one does.
use std::error::Error;
use std::{fmt, io};

#[derive(Debug)]
struct Bad(u32);

impl fmt::Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad {}", self.0)
    }
}

impl Error for Bad {}

#[derive(Debug)]
enum Parsing {
    Number(std::num::ParseIntError),
    Empty { at: usize },
}

impl fmt::Display for Parsing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Parsing::Number(e) => write!(f, "number: {e}"),
            Parsing::Empty { at } => write!(f, "empty at {at}"),
        }
    }
}

impl Error for Parsing {}

fn convert(b: Bad) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, b)
}

fn text(bytes: &[u8]) -> io::Result<&str> {
    std::str::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn parsed(s: &str, at: usize) -> io::Result<i32> {
    if s.is_empty() {
        return Err(io::Error::other(Parsing::Empty { at }));
    }
    s.parse().map_err(|e| io::Error::other(Parsing::Number(e)))
}

struct Writer<'a> {
    to: &'a mut dyn fmt::Write,
}

impl io::Write for Writer<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let s =
            std::str::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        self.to
            .write_str(s)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        Ok(s.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() {
    let e = convert(Bad(3));
    println!("{e} {e:?} {:?}", e.kind());
    for bytes in [&b"fine"[..], &[b'a', 0xff], &[0xe2, 0x82]] {
        match text(bytes) {
            Ok(s) => println!("{s}"),
            Err(e) => println!("{e} | {e:?} | {:?}", e.kind()),
        }
    }
    println!(
        "{:?} {:?} {:?}",
        parsed("7", 0).unwrap(),
        parsed("", 4),
        parsed("x", 0)
    );
    let said = io::Error::new(io::ErrorKind::NotFound, "plain");
    println!(
        "{said} {said:?} {:?}",
        io::Error::other(String::from("owned"))
    );
    let mut out = String::new();
    {
        use io::Write;
        let mut w = Writer { to: &mut out };
        println!(
            "{:?} {:?}",
            w.write(b"abc").unwrap(),
            w.write(&[0xff]).map_err(|e| e.to_string())
        );
    }
    println!("{out}");
}
