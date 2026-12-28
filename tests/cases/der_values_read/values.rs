// What der reads from a reader that it only knows by its trait: a slice of the input, checked and kept, by one reader of values
// that calls another; a header read ahead with a copy of the reader; and values compared behind a reference by a trait.
use std::cmp::Ordering;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error { Short(u32), Long }
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Length(pub u32);
#[derive(Debug, Clone, Copy)]
pub struct Header { pub length: Length }

pub trait Reader<'r>: Sized {
    fn peek_header(&self) -> Result<Header>;
    fn read_byte(&mut self) -> Result<u8> { let mut buf = [0u8]; self.read_into(&mut buf)?; Ok(buf[0]) }
    fn remaining(&self) -> Length;
    fn read_slice(&mut self, len: Length) -> Result<&'r [u8]>;
    fn read_into<'o>(&mut self, buf: &'o mut [u8]) -> Result<&'o [u8]> {
        let input = self.read_slice(Length(buf.len() as u32))?;
        buf.copy_from_slice(input);
        Ok(buf)
    }
    fn read_vec(&mut self, len: Length) -> Result<Vec<u8>> {
        let mut bytes = vec![0u8; len.0 as usize];
        self.read_into(&mut bytes)?;
        Ok(bytes)
    }
}
#[derive(Clone)]
pub struct SliceReader<'a> { pub bytes: &'a [u8], pub position: usize }
impl<'a> Reader<'a> for SliceReader<'a> {
    fn peek_header(&self) -> Result<Header> { Header::decode(&mut self.clone()) }
    fn remaining(&self) -> Length { Length((self.bytes.len() - self.position) as u32) }
    fn read_slice(&mut self, len: Length) -> Result<&'a [u8]> {
        let end = self.position + len.0 as usize;
        let slice = self.bytes.get(self.position..end).ok_or(Error::Short(len.0))?;
        self.position = end;
        Ok(slice)
    }
}
pub trait DecodeValue<'a>: Sized { fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self>; }
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BytesRef<'a> { length: Length, inner: &'a [u8] }
impl<'a> BytesRef<'a> {
    pub fn new(slice: &'a [u8]) -> Result<Self> { if slice.len() > 5 { Err(Error::Long) } else { Ok(BytesRef { length: Length(slice.len() as u32), inner: slice }) } }
}
impl<'a> DecodeValue<'a> for BytesRef<'a> {
    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { reader.read_slice(header.length).and_then(Self::new) }
}

pub trait ValueOrd { fn value_cmp(&self, other: &Self) -> Result<Ordering>; }
pub trait OrdIsValueOrd: Ord {}
impl<T> ValueOrd for T where T: OrdIsValueOrd { fn value_cmp(&self, other: &Self) -> Result<Ordering> { Ok(self.cmp(other)) } }
impl OrdIsValueOrd for BytesRef<'_> {}
impl OrdIsValueOrd for String {}
pub struct EncodeValueRef<'a, T>(pub &'a T);
impl<'a, T: ValueOrd> ValueOrd for EncodeValueRef<'a, T> { fn value_cmp(&self, other: &Self) -> Result<Ordering> { self.0.value_cmp(other.0) } }

pub trait Decode<'a>: Sized { fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Self>; }
impl<'a> Decode<'a> for Length { fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Self> { Ok(Length(reader.read_byte()? as u32)) } }
impl<'a> Decode<'a> for Header { fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Self> { Ok(Header { length: Length::decode(reader)? }) } }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Number<'a> { pub inner: BytesRef<'a> }
impl<'a> DecodeValue<'a> for Number<'a> {
    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { Ok(Number { inner: BytesRef::decode_value(reader, header)? }) }
}
pub fn decode_as<'a, T: DecodeValue<'a>>(bytes: &'a [u8]) -> Result<T> {
    let mut reader = SliceReader { bytes, position: 1 };
    let header = Header { length: Length(bytes.len() as u32 - 1) };
    let value = T::decode_value(&mut reader, header)?;
    if reader.remaining() == Length(0) { Ok(value) } else { Err(Error::Long) }
}
