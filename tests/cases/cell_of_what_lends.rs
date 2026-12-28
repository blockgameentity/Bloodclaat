// A `RefCell` field whose value lends bytes, as a reader over a slice: read through `&self`, written through `&mut self`.
use std::cell::RefCell;

mod inner {
    #[derive(Clone)]
    struct Rest<'i> {
        bytes: &'i [u8],
    }

    #[derive(Clone)]
    pub struct Lines<'i> {
        rest: Rest<'i>,
        label: &'i str,
        buf: [u8; 4],
        pos: usize,
        cap: usize,
    }

    impl<'i> Lines<'i> {
        pub fn new(rest: &'i [u8], label: &'i str) -> Self {
            Lines { rest: Rest { bytes: rest }, label, buf: [0; 4], pos: 0, cap: 0 }
        }

        pub fn left(&self) -> usize {
            self.rest.bytes.len() + self.cap - self.pos
        }

        pub fn label(&self) -> &'i str {
            self.label
        }

        pub fn peek(&self) -> Option<u8> {
            self.buf[self.pos..self.cap].first().or(self.rest.bytes.first()).copied()
        }

        pub fn copy_to<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], String> {
            for at in 0..out.len() {
                if self.pos == self.cap {
                    let n = self.rest.bytes.len().min(4);
                    if n == 0 {
                        return Err(format!("ends after {at}"));
                    }
                    self.buf[..n].copy_from_slice(&self.rest.bytes[..n]);
                    self.rest.bytes = &self.rest.bytes[n..];
                    self.pos = 0;
                    self.cap = n;
                }
                out[at..at + 1].copy_from_slice(&self.buf[self.pos..self.pos + 1]);
                self.pos += 1;
            }
            Ok(out)
        }
    }
}

#[derive(Clone)]
struct Reader<'i> {
    lines: RefCell<inner::Lines<'i>>,
    position: usize,
}

impl<'i> Reader<'i> {
    fn new(from: &'i [u8]) -> Reader<'i> {
        let lines = inner::Lines::new(from, "KEY");
        Reader { lines: RefCell::new(lines), position: 0 }
    }

    fn label(&self) -> &'i str {
        self.lines.borrow().label()
    }

    fn peek(&self) -> Option<u8> {
        self.lines.borrow().peek()
    }

    fn header(&self) -> Result<[u8; 2], String> {
        let mut two = [0; 2];
        self.clone().read_into(&mut two)?;
        Ok(two)
    }

    fn read_into<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8], String> {
        let bytes = self.lines.borrow_mut().copy_to(out)?;
        self.position += bytes.len();
        Ok(bytes)
    }

    fn left(self) -> usize {
        self.lines.into_inner().left()
    }
}

fn main() {
    let from = b"abcdefghij".to_vec();
    let mut reader = Reader::new(&from);
    println!("{} {:?} {:?}", reader.label(), reader.peek(), reader.header());
    let mut three = [0; 3];
    println!("{:?} {} {:?}", reader.read_into(&mut three), reader.position, reader.peek());
    let mut other = reader.clone();
    println!("{:?} {:?} {:?}", other.read_into(&mut three), other.peek(), reader.peek());
    println!("{:?} {:?}", reader.read_into(&mut three), reader.header());
    let mut nine = [0; 9];
    println!("{:?} {}", other.read_into(&mut nine), reader.position);
    println!("{}", reader.left());
}
