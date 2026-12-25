// A generic constructor that only stores a reader, as serde_json's `Deserializer::new`, next to generic
// methods that call its `&mut self` methods, also where the constructor calls a `&self` one: it stays
// generic, the callers are copied.

trait Read {
    fn next(&mut self) -> Option<u8>;
    fn position(&self) -> usize;
}

struct Bytes<'a> {
    slice: &'a [u8],
    index: usize,
}

impl<'a> Read for Bytes<'a> {
    fn next(&mut self) -> Option<u8> {
        let got = self.slice.get(self.index).copied();
        self.index += 1;
        got
    }

    fn position(&self) -> usize {
        self.index
    }
}

struct Deserializer<R> {
    read: R,
    scratch: Vec<u8>,
}

impl<R: Read> Deserializer<R> {
    fn new(read: R) -> Self {
        let at = read.position();
        Deserializer { read, scratch: Vec::with_capacity(at + 4) }
    }

    fn word(&mut self) -> usize {
        while let Some(b) = self.read.next() {
            if b == b' ' {
                break;
            }
            self.scratch.push(b);
        }
        self.scratch.len()
    }
}

fn from_trait<R: Read>(read: R) -> (usize, usize) {
    let mut de = Deserializer::new(read);
    let first = de.word();
    (first, de.word())
}

fn first<R: Read>(mut read: R) -> (Option<u8>, usize) {
    let got = read.next();
    (got, read.position())
}

fn from_slice(slice: &[u8]) -> (usize, usize) {
    from_trait(Bytes { slice, index: 0 })
}

fn main() {
    let text: Vec<u8> = b"one three five".to_vec();
    println!("{:?}", from_slice(&text));
    println!("{:?}", first(Bytes { slice: &text, index: 0 }));
}
