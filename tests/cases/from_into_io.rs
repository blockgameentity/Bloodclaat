//! A conversion into `io::Error` written by the program, used by `?`, `into` and `from`.
use std::io;

pub struct Errno(pub i32);

impl From<Errno> for io::Error {
    fn from(e: Errno) -> io::Error {
        io::Error::from_raw_os_error(e.0)
    }
}

fn raw(n: i32) -> Result<i32, Errno> {
    if n > 0 {
        return Err(Errno(n));
    }
    Ok(n)
}

fn step(n: i32) -> io::Result<i32> {
    let got = raw(n)?;
    Ok(got)
}

pub fn run() -> String {
    let a: io::Error = Errno(2).into();
    let b = io::Error::from(Errno(13));
    format!("{a} {b} {:?} {:?}", step(5).map_err(|e| e.to_string()), step(0).map_err(|e| e.kind()))
}
