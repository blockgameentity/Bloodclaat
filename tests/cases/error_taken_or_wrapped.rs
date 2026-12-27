// An error of the program made into an io::Error: the one it holds is taken out, or it is wrapped whole.
use std::{error, fmt, io};
enum Code {
    Message(Box<str>),
    Io(io::Error),
    Eof,
}
struct Inner {
    code: Code,
    line: usize,
}
pub struct Error {
    err: Box<Inner>,
}
#[derive(PartialEq)]
enum Category {
    Io,
    Data,
    Eof,
}
impl Error {
    fn classify(&self) -> Category {
        match self.err.code {
            Code::Message(_) => Category::Data,
            Code::Io(_) => Category::Io,
            Code::Eof => Category::Eof,
        }
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.err.code {
            Code::Message(m) => write!(f, "{m} at line {}", self.err.line),
            Code::Io(e) => fmt::Display::fmt(e, f),
            Code::Eof => f.write_str("the end"),
        }
    }
}
impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Error({:?})", self.to_string())
    }
}
impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match &self.err.code {
            Code::Io(err) => err.source(),
            _ => None,
        }
    }
}
impl Error {
    fn text(self) -> Box<str> {
        match self.err.code {
            Code::Message(m) => m,
            _ => self.to_string().into_boxed_str(),
        }
    }
}
impl From<Error> for io::Error {
    fn from(j: Error) -> Self {
        if let Code::Io(err) = j.err.code {
            err
        } else {
            match j.classify() {
                Category::Io => unreachable!(),
                Category::Data => io::Error::new(io::ErrorKind::InvalidData, j),
                Category::Eof => io::Error::new(io::ErrorKind::UnexpectedEof, j),
            }
        }
    }
}
fn made(code: Code) -> Error {
    Error {
        err: Box::new(Inner { code, line: 3 }),
    }
}
fn main() {
    for code in [
        Code::Message("bad".into()),
        Code::Io(io::Error::new(io::ErrorKind::NotFound, "gone")),
        Code::Eof,
    ] {
        let e = io::Error::from(made(code));
        println!("{:?} {e} {e:?}", e.kind());
    }
    println!(
        "{} {}",
        made(Code::Eof).text(),
        made(Code::Message("m".into())).text()
    );
}
