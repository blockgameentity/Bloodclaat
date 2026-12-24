//@ gap: an `io::Error` made of a type of the program
use std::{fmt, io};
#[derive(Debug)]
struct Bad(u32);
impl fmt::Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "bad {}", self.0) }
}
impl std::error::Error for Bad {}
fn convert(b: Bad) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, b) }
fn main() { println!("{}", convert(Bad(3))); }
