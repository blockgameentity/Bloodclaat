use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
struct Lost(u32);
impl fmt::Display for Lost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "lost {}", self.0)
    }
}
impl Error for Lost {}

fn text() -> Box<dyn Error + Send + Sync> {
    "boom".into()
}
fn typed() -> Box<dyn Error + Send + Sync> {
    Box::new(Lost(7))
}

fn main() {
    for boxed in [text(), typed()] {
        let e = io::Error::other(boxed);
        println!("{e}");
        println!("{e:?}");
        println!("{:?}", e.kind());
    }
    let n = io::Error::new(io::ErrorKind::InvalidData, typed());
    println!("{n} {:?} {:?}", n.kind(), n.raw_os_error());
}
