//@ gap-beside: type kind dyn
//@ gap-beside: of_reader:
//! An enum of a reader that is translated and a `&mut dyn BufRead` that is not, taken out of its owner, changed and put back:
//! protobuf's `BufReadIter::skip_bytes`. The reader that nothing makes tied the whole enum to a lender.
use std::io::BufRead;

struct Counted {
    at: u64,
    list: Vec<u8>,
}

enum Reader<'a> {
    Own(Counted),
    Lent(&'a mut dyn BufRead),
}

enum Source<'a> {
    Read(Reader<'a>),
    Slice(&'a [u8]),
}

struct Input<'a> {
    source: Source<'a>,
    pos: u64,
}

impl<'a> Reader<'a> {
    fn skip(&mut self, n: u64) -> Result<u64, String> {
        match self {
            Reader::Own(c) => {
                c.at += n;
                if c.at > c.list.len() as u64 { Err(format!("past {}", c.list.len())) } else { Ok(c.at) }
            }
            Reader::Lent(_) => Err("lent".to_string()),
        }
    }
}

impl<'a> Input<'a> {
    fn skip(&mut self, n: u64) -> Result<(), String> {
        match &mut self.source {
            Source::Read(read) => {
                read.skip(n)?;
                self.pos += n;
                Ok(())
            }
            Source::Slice(s) => Err(format!("a slice of {}", s.len())),
        }
    }
}

pub fn of_reader<'a>(r: &'a mut dyn BufRead) -> Input<'a> {
    Input { source: Source::Read(Reader::Lent(r)), pos: 0 }
}

fn main() {
    let mut input = Input { source: Source::Read(Reader::Own(Counted { at: 0, list: vec![1, 2, 3] })), pos: 0 };
    println!("{:?} {:?} {:?} {}", input.skip(1), input.skip(2), input.skip(3), input.pos);
    let mut slice = Input { source: Source::Slice(b"ab"), pos: 0 };
    println!("{:?} {}", slice.skip(1), slice.pos);
}
