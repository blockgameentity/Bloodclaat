// A `Box<dyn Io>` that no type of the program is ever made, as hyper's `Upgraded`.
use std::io;

trait Read {
    fn poll_read(&mut self, into: &mut Vec<u8>) -> io::Result<usize>;
}

trait Io: Read {
    fn id(&self) -> u64;
}

impl<T: ?Sized + Read> Read for Box<T> {
    fn poll_read(&mut self, into: &mut Vec<u8>) -> io::Result<usize> {
        (**self).poll_read(into)
    }
}

struct FromFile(std::fs::File);

impl Read for FromFile {
    fn poll_read(&mut self, into: &mut Vec<u8>) -> io::Result<usize> {
        use std::io::Read as _;
        let mut one = [0u8; 4];
        let n = self.0.read(&mut one)?;
        into.extend_from_slice(&one[..n]);
        Ok(n)
    }
}

struct Rewind<T> {
    pre: Option<Vec<u8>>,
    inner: T,
}

impl<T: Read> Read for Rewind<T> {
    fn poll_read(&mut self, into: &mut Vec<u8>) -> io::Result<usize> {
        if let Some(pre) = self.pre.take() {
            into.extend_from_slice(&pre);
            return Ok(pre.len());
        }
        self.inner.poll_read(into)
    }
}

fn pending() -> Option<Box<dyn Io>> {
    None
}

fn main() {
    let mut out = Vec::new();
    if let Some(mut up) = pending() {
        println!("{} {:?}", up.id(), up.poll_read(&mut out).is_ok());
    }
    let mut r = Rewind { pre: Some(vec![1, 2]), inner: FromFile(std::fs::File::open("/dev/zero").unwrap()) };
    println!("{:?} {:?} {:?}", r.poll_read(&mut out).ok(), r.poll_read(&mut out).ok(), out);
}
