// serde_json's `Error::source`: that of the `io::Error` it holds, which has one only where another error
// that has one was put in it.
use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
enum Code {
    Io(io::Error),
    Syntax(u32),
}

#[derive(Debug)]
struct Failure {
    code: Box<Code>,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &*self.code {
            Code::Io(e) => write!(f, "io: {e}"),
            Code::Syntax(n) => write!(f, "syntax at {n}"),
        }
    }
}

impl Error for Failure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &*self.code {
            Code::Io(err) => err.source(),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Plain;

impl fmt::Display for Plain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "plain")
    }
}

impl Error for Plain {}

fn chain(e: &dyn Error) {
    print!("{e}");
    let mut at = e.source();
    while let Some(s) = at {
        print!(" <- {s}");
        at = s.source();
    }
    println!();
}

fn main() {
    chain(&Failure { code: Box::new(Code::Syntax(7)) });
    chain(&Failure { code: Box::new(Code::Io(io::Error::from_raw_os_error(2))) });
    chain(&Failure { code: Box::new(Code::Io(io::Error::new(io::ErrorKind::Other, "told"))) });
    chain(&Failure { code: Box::new(Code::Io(io::ErrorKind::NotFound.into())) });
    let boxed: Box<dyn Error + Send + Sync> = Box::new(Plain);
    chain(&Failure { code: Box::new(Code::Io(io::Error::other(boxed))) });
    let bare: Box<dyn Error> = Box::new(io::Error::from_raw_os_error(13));
    chain(&*bare);
}
