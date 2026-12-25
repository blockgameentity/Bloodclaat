//@ gap: a reader over lent bytes or text that cannot be read apart from its lender
trait Read {
    fn next(&mut self) -> Option<u8>;
}

struct SliceRead<'a> {
    slice: &'a [u8],
    index: usize,
}

impl<'a> Read for SliceRead<'a> {
    fn next(&mut self) -> Option<u8> {
        let got = self.slice.get(self.index).copied();
        self.index += 1;
        got
    }
}

fn read_new(slice: &[u8]) -> SliceRead<'_> {
    SliceRead { slice, index: 0 }
}

fn count<R: Read>(mut read: R) -> u64 {
    let mut n = 0;
    while read.next().is_some() {
        n += 1;
    }
    n
}

fn of_local() -> u64 {
    let held: Vec<u8> = (0..9).collect();
    count(read_new(&held))
}

fn main() {
    println!("{}", of_local());
}
