//! A `no_std` crate whose trait has default methods that open a file named by an `impl AsRef<Path>`, as rustls-pki-types.
#![no_std]
extern crate alloc;
extern crate std;
use alloc::string::{String, ToString};
use core::marker::PhantomData;
use std::fs::File;
use std::io::{self, Read};

pub struct Lines<R, T> { from: R, _ty: PhantomData<T> }
impl<R: Read, T: Item> Lines<R, T> { pub fn new(from: R) -> Self { Self { from, _ty: PhantomData } } }
impl<R: Read, T: Item> Lines<R, T> {
    pub fn next(&mut self) -> Option<Result<T, Error>> {
        let mut some = [0u8; 64];
        match self.from.read(&mut some) {
            Ok(0) => None,
            Err(e) => Some(Err(Error::Io(e))),
            Ok(n) => Some(T::made(String::from_utf8_lossy(&some[..n]).trim().to_string()).ok_or(Error::Bad)),
        }
    }
}
#[derive(Debug)]
pub enum Error { Io(io::Error), Bad, NoItems }

pub trait Item: Sized {
    fn made(s: String) -> Option<Self>;
    fn first(name: impl AsRef<std::path::Path>) -> Result<Self, Error> { Self::file_iter(name)?.next().unwrap_or(Err(Error::NoItems)) }
    fn file_iter(name: impl AsRef<std::path::Path>) -> Result<Lines<io::BufReader<File>, Self>, Error> {
        Ok(Lines::new(io::BufReader::new(File::open(name).map_err(Error::Io)?)))
    }
}
/// What an item is made by, which every such type gets its reading from, as `PemObjectFilter`.
pub trait Kept { const LEAST: usize; }
impl<T: Kept + From<String>> Item for T { fn made(s: String) -> Option<Self> { if s.len() < T::LEAST { None } else { Some(T::from(s)) } } }
#[derive(Debug, PartialEq)]
pub struct Word(pub String);
impl Kept for Word { const LEAST: usize = 1; }
impl From<String> for Word { fn from(s: String) -> Self { Word(s) } }
#[derive(Debug, PartialEq)]
pub struct Size(pub usize);
impl Kept for Size { const LEAST: usize = 4; }
impl From<String> for Size { fn from(s: String) -> Self { Size(s.len()) } }
/// One that no program reads from a file.
#[derive(Debug, PartialEq)]
pub struct Flag(pub bool);
impl Kept for Flag { const LEAST: usize = 0; }
impl From<String> for Flag { fn from(s: String) -> Self { Flag(s == "yes") } }
