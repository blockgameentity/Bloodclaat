// The error of a `read` that a match takes and answers, by a plain reader and by one of any type, as rustls-pki-types' PEM.
use std::fs::File;
use std::io::{self, BufReader, Read};

#[derive(Debug)]
pub enum Error { Io(io::Error), End }

fn plain(from: &mut BufReader<File>) -> Result<usize, Error> {
    let mut some = [0u8; 4];
    match from.read(&mut some) { Ok(0) => Err(Error::End), Err(e) => Err(Error::Io(e)), Ok(n) => Ok(n) }
}
fn given<R: Read>(from: &mut R) -> Result<usize, Error> {
    let mut some = [0u8; 4];
    match from.read(&mut some) { Ok(0) => Err(Error::End), Err(e) => Err(Error::Io(e)), Ok(n) => Ok(n) }
}
fn sized<R: Read>(from: &mut R) -> Result<&'static str, Error> {
    let mut some = [0u8; 9];
    match from.read(&mut some) { Ok(0) => Err(Error::End), Ok(1..=4) => Ok("few"), Err(e) => Err(Error::Io(e)), Ok(8) => Ok("all"), Ok(_) => Ok("some") }
}
pub struct Held<R> { from: R, seen: usize }
impl<R: Read> Held<R> {
    pub fn next(&mut self) -> Option<Result<usize, Error>> {
        let mut some = [0u8; 4];
        match self.from.read(&mut some) {
            Ok(0) => None,
            Err(e) => Some(Err(Error::Io(e))),
            Ok(n) => { self.seen += n; Some(Ok(n + some[0] as usize)) }
        }
    }
}

pub fn run() -> String {
    let at = std::env::temp_dir().join(format!("read_error_kept_{}", std::process::id()));
    std::fs::write(&at, "alphabet").unwrap();
    let mut file = BufReader::new(File::open(&at).unwrap());
    let mut out = format!("{:?} {:?} {:?} ", plain(&mut file), given(&mut file), plain(&mut file));
    for text in ["alphabet", "bet", "alpha", ""] { out += &format!("{:?} ", sized(&mut std::io::Cursor::new(text.as_bytes().to_vec()))); }
    let mut held = Held { from: BufReader::new(File::open(&at).unwrap()), seen: 0 };
    while let Some(r) = held.next() { out += &format!("{r:?} "); }
    std::fs::remove_file(&at).unwrap();
    let mut folder = Held { from: File::open(std::env::temp_dir()).unwrap(), seen: 0 };
    format!("{out}{} {}", held.seen, matches!(folder.next(), Some(Err(Error::Io(_)))))
}
