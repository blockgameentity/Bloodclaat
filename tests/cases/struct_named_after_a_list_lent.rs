// A cursor made over a `&Vec` itself, kept in a struct for as long as a method reads through it.
trait Source {
    fn byte(&mut self) -> Option<u8>;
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
}

struct Decoder<T> {
    reader: T,
    seen: Vec<u8>,
}

impl<T: Source> Decoder<T> {
    fn new(reader: T) -> Decoder<T> { Decoder { reader, seen: Vec::new() } }
    fn head(&mut self) -> Result<(), String> {
        while let Some(b) = self.reader.byte() {
            if b == 0 { return Ok(()); }
            self.seen.push(b);
        }
        Err(format!("no end after {}", self.seen.len()))
    }
    fn seen(&self) -> Option<&Vec<u8>> { if self.seen.is_empty() { None } else { Some(&self.seen) } }
}

struct Held {
    input: Vec<u8>,
    count: Option<usize>,
}

impl Held {
    fn first(&mut self) -> Result<Option<Vec<u8>>, String> {
        let mut d = Decoder::new(Cursor::new(&self.input));
        d.head()?;
        let seen = d.seen().cloned();
        self.count = Some(seen.as_ref().map(|s| s.len()).unwrap_or(0));
        Ok(seen)
    }
    fn sliced(&mut self) -> Result<Vec<u8>, String> {
        let mut d = Decoder::new(Cursor::new(self.input.as_slice()));
        d.head()?;
        self.count = None;
        Ok(d.seen)
    }
}

fn main() {
    let mut h = Held { input: vec![1, 2, 0, 3], count: None };
    println!("{:?} {:?}", h.first(), h.count);
    println!("{:?} {:?}", h.sliced(), h.count);
    h.input.truncate(2);
    println!("{:?} {:?} {:?}", h.first(), h.sliced(), h.count);
    h.input = vec![0];
    println!("{:?} {:?}", h.first(), h.count);
}
