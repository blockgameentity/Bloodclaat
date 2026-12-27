//! A trait that answers a reader of an implementer's choice over the bytes it is given.

trait Codec {
    type Reader<'a>;
    fn reader<'a>(&self, input: &'a [u8]) -> Self::Reader<'a>;
    fn checked<'a>(&self, input: &'a [u8]) -> Result<Self::Reader<'a>, String>;
}

struct Lines {
    from: usize,
}

struct LineReader<'a> {
    left: &'a [u8],
}

impl Codec for Lines {
    type Reader<'a> = LineReader<'a>;
    fn reader<'a>(&self, input: &'a [u8]) -> LineReader<'a> {
        LineReader { left: &input[self.from..] }
    }
    fn checked<'a>(&self, input: &'a [u8]) -> Result<LineReader<'a>, String> {
        if input.len() < self.from {
            return Err(format!("{} bytes of {}", input.len(), self.from));
        }
        Ok(self.reader(input))
    }
}

/// One whose reader borrows nothing.
struct Sum;

impl Codec for Sum {
    type Reader<'a> = u64;
    fn reader<'a>(&self, input: &'a [u8]) -> u64 {
        input.iter().map(|b| u64::from(*b)).sum()
    }
    fn checked<'a>(&self, input: &'a [u8]) -> Result<u64, String> {
        Ok(self.reader(input))
    }
}

fn main() {
    let mut bytes = vec![3, 4, 5];
    let lines = Lines { from: 1 };
    let reader = lines.reader(&bytes);
    println!("{:?}", reader.left);
    match lines.checked(&bytes[2..]) {
        Ok(reader) => println!("{:?}", reader.left),
        Err(e) => println!("{e}"),
    }
    println!("{:?}", lines.checked(&[]).map(|r| r.left.len()));
    let total = Sum.reader(&bytes);
    bytes.push(6);
    println!("{total} {:?}", Sum.checked(&bytes));
}
