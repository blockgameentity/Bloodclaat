//! A reader over borrowed bytes, made in a function and lent to a trait's method that makes a value of any type.
#[derive(Debug, PartialEq)]
enum Kind {
    Short,
    Long,
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn init(bytes: &'a [u8]) -> Self {
        Reader { bytes, at: 0 }
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.bytes.len() - self.at < n {
            return None;
        }
        let from = self.at;
        self.at += n;
        Some(&self.bytes[from..from + n])
    }

    fn any_left(&self) -> bool {
        self.at < self.bytes.len()
    }
}

trait Codec<'a>: Sized {
    fn read(r: &mut Reader<'a>) -> Result<Self, String>;

    fn read_bytes(bytes: &'a [u8]) -> Result<Self, String> {
        let mut r = Reader::init(bytes);
        Self::read(&mut r)
    }
}

trait Decode<'a>: Sized {
    fn decode(r: &mut Reader<'a>, kind: Kind) -> Result<Self, String>;
}

#[derive(Debug)]
struct Signed {
    scheme: u8,
    sig: Vec<u8>,
}

impl Codec<'_> for Signed {
    fn read(r: &mut Reader) -> Result<Self, String> {
        let scheme = r.take(1).ok_or("no scheme")?[0];
        Ok(Signed { scheme, sig: r.take(2).ok_or_else(|| "no sig".to_string())?.to_vec() })
    }
}

#[derive(Debug)]
struct Client {
    key: Vec<u8>,
}

#[derive(Debug)]
struct Server {
    first: u8,
    second: u8,
}

impl<'a> Decode<'a> for Client {
    fn decode(r: &mut Reader<'a>, kind: Kind) -> Result<Self, String> {
        let n = if kind == Kind::Short { 1 } else { 3 };
        Ok(Client { key: r.take(n).ok_or("no key")?.to_vec() })
    }
}

impl<'a> Decode<'a> for Server {
    fn decode(r: &mut Reader<'a>, kind: Kind) -> Result<Self, String> {
        if kind == Kind::Long {
            return Err("too long".to_string());
        }
        let both = r.take(2).ok_or("no pair")?;
        Ok(Server { first: both[0], second: both[1] })
    }
}

fn decode_params<'a, T: Decode<'a>>(kind: Kind, count: &mut u32, params: &'a [u8]) -> Result<T, String> {
    let mut rd = Reader::init(params);
    let made = T::decode(&mut rd, kind)?;
    *count += 1;
    match rd.any_left() {
        false => Ok(made),
        true => Err("bytes left".to_string()),
    }
}

enum Payload {
    Known(Server),
    Unknown(Vec<u8>),
}

impl Payload {
    fn unwrap_given(&self, kind: Kind) -> Option<(Server, Signed)> {
        if let Self::Unknown(bytes) = self {
            let mut rd = Reader::init(bytes);
            let made = (Server::decode(&mut rd, kind).ok()?, Signed::read(&mut rd).ok()?);
            if !rd.any_left() {
                return Some(made);
            }
        }
        None
    }
}

fn main() {
    let mut count = 0;
    println!("{:?}", decode_params::<Client>(Kind::Long, &mut count, &[1, 2, 3]));
    println!("{:?}", decode_params::<Client>(Kind::Short, &mut count, &[1, 2, 3]));
    println!("{:?} {count}", decode_params::<Server>(Kind::Short, &mut count, &[8, 9]).map(|s| s.first + s.second));
    println!("{:?}", Signed::read_bytes(&[4, 5, 6]).map(|s| (s.scheme, s.sig)));
    println!("{:?}", Payload::Unknown(vec![1, 2, 3, 4, 5]).unwrap_given(Kind::Short));
    println!("{:?}", Payload::Unknown(vec![1, 2, 3, 4]).unwrap_given(Kind::Short).is_none());
    println!("{:?}", Payload::Known(Server { first: 0, second: 0 }).unwrap_given(Kind::Short).is_none());
}
