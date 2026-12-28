//@ gap: write through a `&mut` held in a struct or answered by a call
//@ gap: a local that holds a slice, lent for writing to a closure the function is given
// A reader of a part, as der's `NestedReader`, which holds a `&mut` to the reader within: what it reads through that is a gap,
// and so is the closure that is given such a reader. The rest of the trait is translated around them, and Blood takes it.
type Result<T> = std::result::Result<T, u32>;
trait Reader<'r>: Sized {
    fn remaining(&self) -> usize;
    fn read_into<'o>(&mut self, buf: &'o mut [u8]) -> Result<&'o [u8]>;
    fn read_byte(&mut self) -> Result<u8> { let mut buf = [0u8]; self.read_into(&mut buf)?; Ok(buf[0]) }
    fn read_nested<'n, T, F: FnOnce(&mut NestedReader<'n, Self>) -> Result<T>>(&'n mut self, len: usize, f: F) -> Result<T> {
        let mut reader = NestedReader::new(self, len)?;
        let ret = f(&mut reader)?;
        if reader.remaining() == 0 { Ok(ret) } else { Err(99) }
    }
}
struct SliceReader<'a> { bytes: &'a [u8] }
impl<'a> Reader<'a> for SliceReader<'a> {
    fn remaining(&self) -> usize { self.bytes.len() }
    fn read_into<'o>(&mut self, buf: &'o mut [u8]) -> Result<&'o [u8]> {
        if buf.len() > self.bytes.len() { return Err(buf.len() as u32); }
        let (first, rest) = self.bytes.split_at(buf.len());
        buf.copy_from_slice(first);
        self.bytes = rest;
        Ok(buf)
    }
}
struct NestedReader<'i, R> { inner: &'i mut R, left: usize }
impl<'i, 'r, R: Reader<'r>> NestedReader<'i, R> {
    fn new(inner: &'i mut R, len: usize) -> Result<Self> { if len <= inner.remaining() { Ok(NestedReader { inner, left: len }) } else { Err(1) } }
}
impl<'i, 'r, R: Reader<'r>> Reader<'r> for NestedReader<'i, R> {
    fn remaining(&self) -> usize { self.left }
    fn read_into<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8]> {
        self.left -= out.len();
        self.inner.read_into(out)
    }
}

fn main() {
    let mut reader = SliceReader { bytes: &[1, 2, 3, 4] };
    println!("{:?}", reader.read_byte());
    println!("{:?}", reader.read_nested(2, |r| Ok((r.read_byte()?, r.read_byte()?))));
}
