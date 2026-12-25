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
        let got = self.slice.get(self.index).copied();
        self.index += 1;
        got
    }
}

fn sum<R: Read>(mut read: R) -> Result<u64, String> {
    let mut total = 0;
    while let Some(b) = read.next() {
        if !b.is_ascii_digit() {
            return Err(format!("not a digit: {b}"));
        }
        total += u64::from(b - b'0');
    }
    Ok(total)
}

fn from_slice(v: &[u8]) -> Result<u64, String> {
    sum(SliceRead::new(v))
}

fn main() {
    let owned: Vec<u8> = (0..40).map(|i| b'0' + (i % 10)).collect();
    println!("{:?}", from_slice(&owned));
    println!("{:?}", from_slice(&format!("12{}", 34).into_bytes()));
    println!("{:?}", from_slice(b"12x4"));
    let first = from_slice(&owned[..7]);
    let second = from_slice(&owned[7..]);
    drop(owned);
    println!("{first:?} {second:?}");
}
