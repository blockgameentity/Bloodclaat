//! A cursor over a reader of the program's choosing, standard input's lock or a buffered file, as an archive library's
//! `ReaderCursor`: it drains what a closure left into a sink, reads on past an interruption, and asks for the end.
use std::fs::File;
use std::io::{self, BufReader, Read};

struct ReaderCursor<'a, R: ?Sized> {
    reader: &'a mut R,
}

impl<'a, R: Read + ?Sized> ReaderCursor<'a, R> {
    fn new(reader: &'a mut R) -> Self {
        Self { reader }
    }

    fn read_exact(&mut self, bytes: &mut [u8]) -> Result<(), String> {
        self.reader.read_exact(bytes).map_err(|error| {
            if error.kind() == io::ErrorKind::UnexpectedEof { "cut".to_string() } else { error.to_string() }
        })
    }

    fn token<T>(&mut self, with: impl FnOnce(u64, &mut u64, &mut R) -> Result<T, String>) -> Result<T, String> {
        let mut size = [0u8; 1];
        self.read_exact(&mut size)?;
        let len = (size[0] - b'0') as u64;
        let mut remaining = len;
        let outcome = with(len, &mut remaining, self.reader)?;
        if remaining != 0 {
            let mut rest = (&mut *self.reader).take(remaining);
            io::copy(&mut rest, &mut io::sink()).map_err(|e| e.to_string())?;
            if rest.limit() != 0 {
                return Err(format!("{} missing", rest.limit()));
            }
        }
        Ok(outcome)
    }

    fn is_exhausted(&mut self) -> Result<bool, io::Error> {
        let mut byte = [0];
        loop {
            match self.reader.read(&mut byte) {
                Ok(0) => return Ok(true),
                Ok(_) => return Ok(false),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    }
}

fn after(name: &[u8], previous: Option<&[u8]>) -> bool {
    previous.is_none_or(|p| p < name)
}

fn parse<R: Read + ?Sized>(reader: &mut R) -> Result<Vec<String>, String> {
    let mut cursor = ReaderCursor::new(reader);
    let mut found = Vec::new();
    let mut previous: Vec<u8> = Vec::new();
    let mut have_previous = false;
    for _ in 0..3 {
        let name = cursor.token(|len, remaining, reader| {
            let mut name = vec![0u8; len.min(2) as usize];
            reader.read_exact(&mut name).map_err(|e| format!("{:?}", e.kind()))?;
            *remaining -= name.len() as u64;
            Ok(name)
        })?;
        let sorted = after(&name, have_previous.then_some(previous.as_slice()));
        found.push(format!("{} {sorted}", String::from_utf8_lossy(&name)));
        have_previous = true;
        previous.clear();
        previous.extend_from_slice(&name);
    }
    found.push(format!("{:?}", cursor.is_exhausted().map_err(|e| e.to_string())));
    Ok(found)
}

fn read(path: Option<&str>) -> Result<Vec<String>, String> {
    let read = if let Some(path) = path {
        let file = File::open(path).map_err(|e| e.to_string())?;
        parse(&mut BufReader::new(file))
    } else {
        parse(&mut io::stdin().lock())
    };
    read.map_err(|e| format!("cannot read: {e}"))
}

fn main() {
    println!("{:?}", read(None));
    println!("{:?}", read(None));
    println!("{:?}", read(Some("/dev/null")));
    println!("{:?}", read(Some("/dev/null/none")));
}
