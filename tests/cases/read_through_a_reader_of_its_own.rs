// What a function reads out of bytes it was lent through a reader made in a closure, as webpki's `names` does: it
// borrows the bytes, not the reader.
#[derive(Clone, Copy)]
struct Input<'a> { value: &'a [u8] }
struct Reader<'a> { input: Input<'a>, at: usize }
impl<'a> Reader<'a> {
    fn new(input: Input<'a>) -> Self { Reader { input, at: 0 } }
    fn byte(&mut self) -> Result<u8, Error> { let b = self.input.value.get(self.at).ok_or(Error::End)?; self.at += 1; Ok(*b) }
    fn take(&mut self, n: usize) -> Result<Input<'a>, Error> {
        let part = self.input.value.get(self.at..self.at + n).ok_or(Error::End)?;
        self.at += n;
        Ok(Input { value: part })
    }
}
#[derive(Debug, PartialEq)]
enum Error { End, Bad }

fn tagged<'a>(reader: &mut Reader<'a>) -> Result<(u8, Input<'a>), Error> { let tag = reader.byte()?; let n = reader.byte()?; Ok((tag, reader.take(n as usize)?)) }

trait FromDer<'a>: Sized + 'a { fn from_der(reader: &mut Reader<'a>) -> Result<Self, Error>; }
struct Names<'a> { reader: Reader<'a> }
impl<'a> Iterator for Names<'a> { type Item = u8; fn next(&mut self) -> Option<u8> { self.reader.byte().ok() } }
enum PointName<'a> { Full(Names<'a>), Relative }
impl<'a> FromDer<'a> for PointName<'a> {
    fn from_der(reader: &mut Reader<'a>) -> Result<Self, Error> {
        let (tag, value) = tagged(reader)?;
        match tag { 1 => Ok(PointName::Full(Names { reader: Reader::new(value) })), 2 => Ok(PointName::Relative), _ => Err(Error::Bad) }
    }
}
struct Point<'a> { point: Option<Input<'a>> }
impl<'a> Point<'a> {
    fn names(&self) -> Result<Option<PointName<'a>>, Error> { self.point.map(|input| PointName::from_der(&mut Reader::new(input))).transpose() }
}

fn main() {
    for bytes in [&[1u8, 3, 7, 8, 9][..], &[2, 0], &[3, 0], &[1, 9, 1]] {
        match (Point { point: Some(Input { value: bytes }) }).names() {
            Ok(Some(PointName::Full(names))) => println!("{:?}", names.collect::<Vec<_>>()),
            Ok(Some(PointName::Relative)) => println!("relative"),
            Ok(None) => println!("none"),
            Err(e) => println!("{e:?}"),
        }
    }
    println!("{}", matches!(Point { point: None }.names(), Ok(None)));
}
