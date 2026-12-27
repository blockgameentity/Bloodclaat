// A trait's default method that opens a file named by an `impl AsRef<Path>`, as rustls-pki-types' `pem_file_iter`.
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

pub struct Lines<R, T> { from: R, make: fn(String) -> T }
impl<R: BufRead, T> Lines<R, T> {
    pub fn next(&mut self) -> Option<T> {
        let mut s = String::new();
        match self.from.read_line(&mut s) { Ok(0) | Err(_) => None, Ok(_) => Some((self.make)(s.trim().to_string())) }
    }
}

pub trait Item: Sized {
    fn made(s: String) -> Self;
    fn file_iter(name: impl AsRef<Path>) -> Result<Lines<BufReader<File>, Self>, io::ErrorKind> {
        Ok(Lines { from: BufReader::new(File::open(name).map_err(|e| e.kind())?), make: Self::made })
    }
    fn first(name: impl AsRef<Path>) -> Result<Self, io::ErrorKind> { Self::file_iter(name)?.next().ok_or(io::ErrorKind::NotFound) }
}

#[derive(Debug, PartialEq)]
pub struct Word(String);
impl Item for Word { fn made(s: String) -> Self { Word(s) } }
#[derive(Debug, PartialEq)]
pub struct Size(usize);
impl Item for Size { fn made(s: String) -> Self { Size(s.len()) } }

fn plain(name: impl AsRef<Path>) -> bool { File::open(name).is_ok() }

pub fn run() -> String {
    let at = std::env::temp_dir().join(format!("file_named_by_an_impl_trait_{}", std::process::id()));
    std::fs::write(&at, "alpha\nbe\n").unwrap();
    let mut words = Word::file_iter(&at).unwrap();
    let mut out = format!("{:?} {:?} {:?} ", words.next(), words.next(), words.next());
    let named = at.to_str().unwrap().to_string();
    out += &format!("{:?} {:?} {} ", Size::first(&named), Size::first(at.as_path()), plain(&at));
    std::fs::remove_file(&at).unwrap();
    format!("{out}{:?} {:?} {}", Word::first("/nowhere/at/all"), Size::file_iter(named).is_err(), plain("/nowhere"))
}
