//! What thiserror's derive writes for numbers in a message, for a path, and for a `transparent`
//! variant that hands on another error.
//@ gaps-in: thiserror

use std::error::Error as _;
use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("hash is {actual} bytes; expected {expected}")]
    Length { expected: usize, actual: u64 },
    #[error("{0} entries, {name}", name = .1)]
    Entries(u32, String),
    #[error("cannot read {0}")]
    Read(PathBuf),
    #[error(transparent)]
    Io(#[from] io::Error),
}

fn open(n: u64) -> Result<(), Error> {
    if n == 0 {
        return Err(io::Error::new(io::ErrorKind::NotFound, "nothing there").into());
    }
    Err(Error::Length { expected: 32, actual: n })
}

fn main() {
    for e in [open(0), open(20)] {
        if let Err(e) = e {
            println!("{e}; source: {}", e.source().is_some());
        }
    }
    println!("{}", Error::Entries(3, "sorted".to_string()));
    println!("{}", Error::Read(PathBuf::from("a/b")));
}
