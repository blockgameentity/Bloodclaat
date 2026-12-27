// A trait whose default methods are generic, given to its types by a blanket.
// A default method that opens the file any `AsRef<Path>` names, as rustls-pki-types' PemObject.
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::marker::PhantomData;
use std::path::Path;

#[derive(Debug)]
pub enum Error { Io(io::ErrorKind), None }

pub struct ReadIter<R, T> { rd: R, _ty: PhantomData<T> }

impl<R: BufRead, T: Item> ReadIter<R, T> { pub fn new(rd: R) -> Self { Self { rd, _ty: PhantomData } } }

impl<R: BufRead, T: Item> Iterator for ReadIter<R, T> {
    type Item = Result<T, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        T::from_line("key x").map(Ok)
    }
}

pub trait Item: Sized {
    fn from_line(line: &str) -> Option<Self>;
    fn from_file(name: impl AsRef<Path>) -> Result<Self, Error> { match Self::file_iter(name)?.next() { Some(r) => r, None => Err(Error::None) } }
    fn file_iter(name: impl AsRef<Path>) -> Result<ReadIter<BufReader<File>, Self>, Error> {
        Ok(ReadIter::new(BufReader::new(File::open(name).map_err(|e| Error::Io(e.kind()))?)))
    }
}

pub trait Tag: Sized { const TAG: &'static str; fn made(s: String) -> Self; }
impl<T: Tag> Item for T { fn from_line(l: &str) -> Option<Self> { l.strip_prefix(T::TAG).map(|s| T::made(s.into())) } }

pub mod other { pub fn n() -> u8 { 3 } }

#[derive(Debug)]
pub struct Key(String);
#[derive(Debug)]
pub struct Cert(String);
impl Tag for Key { const TAG: &'static str = "key "; fn made(s: String) -> Self { Key(s) } }
impl Tag for Cert { const TAG: &'static str = "cert "; fn made(s: String) -> Self { Cert(s) } }
