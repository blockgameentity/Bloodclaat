// A cursor made over a list's slice, whose methods are written for each type it is over.
trait Source {
    fn byte(&mut self) -> Option<u8>;
    fn left(&self) -> usize;
}

struct Cursor<T> {
    stream: T,
    at: usize,
}

impl<T: AsRef<[u8]>> Cursor<T> {
    fn new(stream: T) -> Cursor<T> { Cursor { stream, at: 0 } }
}

impl<T: AsRef<[u8]>> Source for Cursor<T> {
    fn byte(&mut self) -> Option<u8> {
        let b = self.stream.as_ref().get(self.at).copied();
        self.at += 1;
        b
    }
    fn left(&self) -> usize { self.stream.as_ref().len().saturating_sub(self.at) }
}

struct Decoder<T> {
    reader: T,
    seen: Vec<u8>,
}

impl<T: Source> Decoder<T> {
    fn new(reader: T) -> Decoder<T> { Decoder { reader, seen: Vec::new() } }
    fn head(&mut self) -> Result<usize, String> {
        while let Some(b) = self.reader.byte() {
            if b == 0 { return Ok(self.reader.left()); }
            self.seen.push(b);
        }
        Err(format!("no end after {}", self.seen.len()))
    }
}

struct Held {
    input: Vec<u8>,
}

impl Held {
    fn count(&self) -> Result<usize, String> {
        let mut d = Decoder::new(Cursor::new(self.input.as_slice()));
        d.head()?;
        Ok(d.seen.len())
    }
}

fn main() {
    let mut input = Vec::new();
    input.extend([1u8, 2, 3, 0, 9]);
    let mut d = Decoder::new(Cursor::new(input.as_slice()));
    println!("{:?} {:?}", d.head(), d.seen);
    println!("{:?}", d.head());
    println!("{:?}", Held { input }.count());
}
