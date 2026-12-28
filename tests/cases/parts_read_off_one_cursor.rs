// Parts read one after another off a cursor, all kept in one struct, as a time zone file is read.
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
    fn tell(&mut self) -> usize {
        self.read_count += 100;
        self.read_count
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
    at: usize,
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
            at: cursor.tell(),
            kinds: cursor.read_exact(header.times)?,
            names: cursor.read_exact(header.names)?,
            header,
        })
    }
}
fn two<'a>(c: &mut Cursor<'a>) -> Result<(State<'a>, State<'a>), Error> {
    let a = State::new(c, true)?;
    let b = State::new(c, false)?;
    Ok((a, b))
}
pub struct Bytes<'a> {
    left: &'a [u8],
}
impl<'a> Bytes<'a> {
    fn read(&mut self, count: usize) -> &'a [u8] {
        let left = self.left;
        self.left = &left[count..];
        &left[..count]
    }
}
#[derive(Debug)]
pub struct Halves<'a> {
    first: &'a [u8],
    left: usize,
    second: &'a [u8],
}
// The cursor is made here, over what the caller lends.
fn halves<'a>(data: &'a [u8]) -> Halves<'a> {
    let mut bytes = Bytes { left: data };
    Halves {
        first: bytes.read(2),
        left: bytes.left.len(),
        second: bytes.read(3),
    }
}
fn state<'a>(data: &'a [u8], count: usize) -> Result<State<'a>, Error> {
    let mut cursor = Cursor::new(data);
    Ok(State {
        size: count,
        times: cursor.read_exact(count)?,
        at: cursor.read_count,
        kinds: cursor.read_exact(1)?,
        names: cursor.read_exact(count)?,
        header: Header { times: 0, names: 0 },
    })
}
fn main() {
    println!("{:?}", halves(b"abcdef"));
    println!("{:?} {:?}", state(b"abcdef", 2), state(b"abcdef", 3));
    let data = vec![2u8, 1, 10, 11, 20, 21, 30, 1, 1, 40, 41, 50, 60];
    let mut c = Cursor::new(&data);
    let a = State::new(&mut c, true);
    let b = State::new(&mut c, false);
    let d = State::new(&mut c, false).map(|s| s.size);
    println!("{a:?} {b:?} {d:?} {}", c.read_count);
    let mut again = Cursor::new(&data);
    match two(&mut again) {
        Ok((a, b)) => {
            let sum: u32 = a.times.iter().chain(b.names).map(|b| *b as u32).sum();
            println!("{sum} {} {:?} {}", a.at, b.kinds, again.read_count);
        }
        Err(e) => println!("{e:?}"),
    }
    println!("{:?}", two(&mut Cursor::new(&data[..9])).is_err());
}
