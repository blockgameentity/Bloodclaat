// A reader made over the bytes of a `str` and read through a trait, as serde_json's `StrRead`:
// the text is lent to it, not copied.
trait Read {
    fn next(&mut self) -> Option<u8>;
}

struct SliceRead<'a> {
    slice: &'a [u8],
    index: usize,
}

impl<'a> SliceRead<'a> {
    fn new(slice: &'a [u8]) -> Self {
        SliceRead { slice, index: 0 }
    }
}

impl<'a> Read for SliceRead<'a> {
    fn next(&mut self) -> Option<u8> {
        let b = self.slice.get(self.index).copied();
        self.index += 1;
        b
    }
}

struct StrRead<'a> {
    delegate: SliceRead<'a>,
}

impl<'a> StrRead<'a> {
    fn new(s: &'a str) -> Self {
        StrRead { delegate: SliceRead::new(s.as_bytes()) }
    }
}

impl<'a> Read for StrRead<'a> {
    fn next(&mut self) -> Option<u8> {
        self.delegate.next()
    }
}

fn sum<R: Read>(mut read: R) -> u32 {
    let mut total = 0;
    while let Some(b) = read.next() {
        total += b as u32;
    }
    total
}

fn from_str(s: &str) -> u32 {
    sum(StrRead::new(s))
}

fn main() {
    let text = format!("ab{}", 1 + 1);
    println!("{} {}", from_str(&text), from_str("z"));
    println!("{text}");
}
