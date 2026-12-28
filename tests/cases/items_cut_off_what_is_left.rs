//! An iterator over lent bytes parses an item off what is left and keeps the rest in its own field, in a match on the parser's answer,
//! as asn1-rs' `SequenceIterator`: the item is lent of the bytes, not of the iterator.

#[derive(Debug, Clone, PartialEq)]
enum Error {
    Short,
    Tag(u8),
}

#[derive(Debug, Clone)]
struct Any<'a> {
    tag: u8,
    data: &'a [u8],
}

impl<'a> Any<'a> {
    fn from_der(bytes: &'a [u8]) -> Result<(&'a [u8], Any<'a>), Error> {
        if bytes.len() < 2 || bytes.len() < 2 + bytes[1] as usize {
            return Err(Error::Short);
        }
        if bytes[0] == 0 {
            return Err(Error::Tag(0));
        }
        let (data, rest) = bytes[2..].split_at(bytes[1] as usize);
        Ok((rest, Any { tag: bytes[0], data }))
    }
}

struct Items<'a> {
    data: &'a [u8],
    has_error: bool,
}

impl<'a> Iterator for Items<'a> {
    type Item = Result<Any<'a>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.has_error || self.data.is_empty() {
            return None;
        }
        match Any::from_der(self.data) {
            Ok((rem, obj)) => {
                self.data = rem;
                Some(Ok(obj))
            }
            Err(e) => {
                self.has_error = true;
                Some(Err(e))
            }
        }
    }
}

/// The same by `if let`, and by a `let` with `?`.
struct Pairs<'a> {
    data: &'a [u8],
}

impl<'a> Pairs<'a> {
    fn one(&mut self) -> Option<Any<'a>> {
        let data = 1;
        if let Ok((rem, obj)) = Any::from_der(self.data) {
            self.data = &rem[data - 1..];
            return Some(obj);
        }
        None
    }
    fn two(&mut self) -> Result<(Any<'a>, Any<'a>), Error> {
        let (rem, a) = Any::from_der(self.data)?;
        self.data = rem;
        let (rem, b) = Any::from_der(self.data)?;
        self.data = rem;
        Ok((a, b))
    }
}

fn second<'a>(bytes: &'a [u8]) -> Option<Any<'a>> {
    let mut items = Items { data: bytes, has_error: false };
    let first = items.next()?.ok()?;
    let second = items.next()?.ok()?;
    if first.tag == second.tag { Some(first) } else { Some(second) }
}

fn main() {
    let bytes = [2, 1, 5, 4, 2, 7, 8, 0, 1, 1, 9];
    for item in (Items { data: &bytes, has_error: false }) {
        println!("{item:?}");
    }
    println!("{:?} {:?}", second(&bytes), second(&bytes[..3]));
    let mut pairs = Pairs { data: &bytes };
    println!("{:?} {:?}", pairs.one(), pairs.two());
    println!("{:?}", pairs.data);
    println!("{:?}", pairs.one());
}
