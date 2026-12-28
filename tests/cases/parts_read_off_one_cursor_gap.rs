//@ gap: State.new: parts read one after another off what lends them, kept in one struct
// Parts read one after another off a cursor, all kept in one struct.
#[derive(Debug, PartialEq)]
pub enum Error {
    Io(u8),
    Bad,
}
impl From<u8> for Error {
    fn from(e: u8) -> Self {
        Error::Io(e)
    }
}
#[derive(Debug)]
pub struct Cursor<'a> {
    remaining: &'a [u8],
    read_count: usize,
}
impl<'a> Cursor<'a> {
    pub fn new(remaining: &'a [u8]) -> Self {
        Self {
            remaining,
            read_count: 0,
        }
    }
    pub fn read_exact(&mut self, count: usize) -> Result<&'a [u8], u8> {
        match (self.remaining.get(..count), self.remaining.get(count..)) {
            (Some(result), Some(remaining)) => {
                self.remaining = remaining;
                self.read_count += count;
                Ok(result)
            }
            _ => Err(7),
        }
    }
}
#[derive(Debug)]
pub struct Header {
    times: usize,
    names: usize,
}
impl Header {
    fn new(c: &mut Cursor) -> Result<Self, Error> {
        let p = c.read_exact(2)?;
        if p[0] == 0 {
            return Err(Error::Bad);
        }
        Ok(Header {
            times: p[0] as usize,
            names: p[1] as usize,
        })
    }
}
#[derive(Debug)]
pub struct State<'a> {
    header: Header,
    size: usize,
    times: &'a [u8],
    kinds: &'a [u8],
    names: &'a [u8],
}
impl<'a> State<'a> {
    fn new(cursor: &mut Cursor<'a>, first: bool) -> Result<Self, Error> {
        let header = Header::new(cursor)?;
        let size = match first {
            true => 1,
            false => 2,
        };
        Ok(Self {
            size,
            times: cursor.read_exact(header.times * size)?,
            kinds: cursor.read_exact(header.times)?,
            names: cursor.read_exact(header.names)?,
            header,
        })
    }
}
fn main() {
    let data = vec![2u8, 1, 10, 11, 20, 21, 30, 1, 1, 40, 41, 50];
    let mut c = Cursor::new(&data);
    let a = State::new(&mut c, true);
    let b = State::new(&mut c, false);
    let d = State::new(&mut c, false).map(|s| s.size);
    println!("{a:?} {b:?} {d:?} {}", c.read_count);
}
