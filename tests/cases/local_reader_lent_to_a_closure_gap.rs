//@ gap: sequence: a local that holds a slice, lent for writing to a closure the function is given
// As AnyRef::sequence of der: Blood lets no closure write such a local, and the function returns early.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Result<Self, u8> {
        if bytes.is_empty() { Err(1) } else { Ok(Reader { bytes, at: 0 }) }
    }
    fn next(&mut self) -> Result<u8, u8> {
        self.at += 1;
        self.bytes.get(self.at - 1).copied().ok_or(2)
    }
}

fn sequence<'a, T>(bytes: &'a [u8], f: impl FnOnce(&mut Reader<'a>) -> Result<T, u8>) -> Result<T, u8> {
    let mut reader = Reader::new(bytes)?;
    let made = f(&mut reader)?;
    if reader.at == bytes.len() { Ok(made) } else { Err(3) }
}

fn main() {
    println!("{:?}", sequence(&[1, 2], |r| Ok(r.next()? + r.next()?)));
    println!("{:?}", sequence(&[1, 2], |r| r.next()));
}
