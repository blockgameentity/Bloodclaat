// A closure that writes one field while another field's method runs it, in a struct whose reader is called `R`: gif's
// decoder.
use std::io::{Cursor, Read};

struct Source<R> {
    from: R,
    taken: usize,
}

impl<R: Read> Source<R> {
    fn next(&mut self, out: &mut [u8]) -> Result<usize, String> {
        let n = self.from.read(out).map_err(|e| e.to_string())?;
        self.taken += n;
        Ok(n)
    }
}

struct Frame {
    width: usize,
}

struct Converter {
    rows: Vec<u8>,
}

impl Converter {
    fn fill(&mut self, frame: &Frame, next: &mut dyn FnMut(&mut [u8]) -> Result<usize, String>) -> Result<bool, String> {
        let mut row = [0; 8];
        let n = next(&mut row[..frame.width])?;
        self.rows.extend_from_slice(&row[..n]);
        Ok(n == frame.width)
    }
}

struct Decoder<R: Read> {
    source: Source<R>,
    converter: Converter,
    frame: Frame,
}

impl<R: Read> Decoder<R> {
    fn new(from: R, width: usize) -> Self {
        Decoder { source: Source { from, taken: 0 }, converter: Converter { rows: Vec::new() }, frame: Frame { width } }
    }

    fn fill(&mut self) -> Result<bool, String> {
        self.converter.fill(&self.frame, &mut |out| self.source.next(out))
    }
}

fn main() {
    let mut decoder = Decoder::new(Cursor::new(vec![1, 2, 3, 4, 5, 6, 7]), 3);
    println!("{:?} {:?}", decoder.fill(), decoder.fill());
    println!("{:?}", decoder.fill());
    println!("{} {:?}", decoder.source.taken, decoder.converter.rows);
}
