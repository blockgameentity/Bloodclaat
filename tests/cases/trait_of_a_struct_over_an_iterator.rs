// A trait is implemented for a struct that holds an iterator with a bound on its items, as fax's `ByteReader<R>`:
// asked for by a bound, called on it in a function that is given it, and on a field of another struct.
use std::convert::Infallible;

trait Bits {
    type Error;

    fn peek(&self, bits: u8) -> Option<u16>;
    fn consume(&mut self, bits: u8) -> Result<(), Self::Error>;

    fn starts_with(&self, bits: u8, data: u16) -> bool {
        self.peek(bits) == Some(data)
    }
}

struct Reader<R> {
    read: R,
    partial: u32,
    valid: u8,
}

impl<E, R: Iterator<Item = Result<u8, E>>> Reader<R> {
    fn new(read: R) -> Result<Self, E> {
        let mut bits = Reader { read, partial: 0, valid: 0 };
        bits.fill()?;
        Ok(bits)
    }

    fn fill(&mut self) -> Result<(), E> {
        while self.valid < 16 {
            match self.read.next() {
                Some(Ok(byte)) => {
                    self.partial = self.partial << 8 | byte as u32;
                    self.valid += 8;
                }
                Some(Err(e)) => return Err(e),
                None => break,
            }
        }
        Ok(())
    }
}

impl<E, R: Iterator<Item = Result<u8, E>>> Bits for Reader<R> {
    type Error = E;

    fn peek(&self, bits: u8) -> Option<u16> {
        if self.valid < bits {
            return None;
        }
        Some((self.partial >> (self.valid - bits)) as u16 & ((1 << bits) - 1))
    }

    fn consume(&mut self, bits: u8) -> Result<(), E> {
        self.valid = self.valid.saturating_sub(bits);
        self.fill()
    }
}

/// How many zeros come before the next one.
fn zeros<B: Bits>(reader: &mut B) -> Option<u16> {
    let mut n = 0;
    while reader.peek(1)? == 0 {
        reader.consume(1).ok()?;
        n += 1;
    }
    Some(n)
}

fn at_end<E, R: Iterator<Item = Result<u8, E>>>(reader: &Reader<R>) -> bool {
    reader.peek(4) == Some(0)
}

fn skip<E, R: Iterator<Item = Result<u8, E>>>(reader: &mut Reader<R>) -> Result<u8, E> {
    let mut n = 0;
    while reader.peek(1) == Some(1) {
        reader.consume(1)?;
        n += 1;
    }
    Ok(n)
}

struct Lines<R> {
    reader: Reader<R>,
    seen: Vec<u8>,
}

impl<E, R: Iterator<Item = Result<u8, E>>> Lines<R> {
    fn new(read: R) -> Result<Self, E> {
        Ok(Lines { reader: Reader::new(read)?, seen: vec![] })
    }

    fn step(&mut self) -> Result<bool, E> {
        if at_end(&self.reader) {
            return Ok(false);
        }
        let ones = skip(&mut self.reader)?;
        self.seen.push(ones);
        self.reader.consume(1)?;
        Ok(true)
    }
}

fn main() {
    let bytes: Vec<Result<u8, Infallible>> = vec![Ok(0b1101_1100), Ok(0b1010_0000), Ok(0)];
    let mut lines = Lines::new(bytes.into_iter()).unwrap();
    while lines.step().unwrap() {}
    println!("{:?} {}", lines.seen, lines.reader.starts_with(3, 0));
    let mut failing = Lines::new(vec![Ok(0xffu8), Ok(0xf0), Err("broken".to_string())].into_iter()).unwrap();
    println!("{:?} {:?}", failing.step(), failing.seen);
    let mut few = Reader::new(vec![Ok::<u8, String>(4), Ok(1)].into_iter()).unwrap();
    println!("{:?} {:?}", zeros(&mut few), few.peek(3));
}
