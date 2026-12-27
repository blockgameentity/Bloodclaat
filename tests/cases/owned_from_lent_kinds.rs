//! What a value lent as a list turns into: an owned list by `ToOwned::to_owned` named as a value, a `Box<[u8]>`
//! from the lent variant, a `Cow` beside an empty literal, a source that is an `io::Error`, and lists by `TryFrom`.
use std::borrow::Cow;
use std::convert::TryFrom;
use std::error::Error;
use std::fmt;

#[derive(Debug)]
enum Kept<'a> {
    Borrowed(&'a [u8]),
    Owned(Box<[u8]>),
}

#[derive(Debug)]
struct Bytes<'a>(Kept<'a>);

impl<'a> Bytes<'a> {
    fn new_owned(bytes: Box<[u8]>) -> Bytes<'static> {
        Bytes(Kept::Owned(bytes))
    }
    fn into_owned(self) -> Bytes<'static> {
        match self.0 {
            Kept::Borrowed(b) => Bytes::new_owned(Box::from(b)),
            Kept::Owned(b) => Bytes::new_owned(b),
        }
    }
}

struct Arcs<'a> {
    raw: Cow<'a, [u8]>,
    relative: bool,
    list: Vec<u8>,
}

impl Arcs<'_> {
    fn sum(&self) -> u32 {
        let bytes = if self.relative {
            &self.raw
        } else if self.raw.is_empty() {
            &[]
        } else {
            &self.raw[1..]
        };
        let more = if self.relative { &self.list } else if self.list.is_empty() { &[] } else { &self.list[1..] };
        more.len() as u32 + bytes.iter().map(|b| *b as u32).sum::<u32>()
    }
}

#[derive(Debug)]
struct Inner;
impl fmt::Display for Inner {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "inner")
    }
}
impl Error for Inner {}

#[derive(Debug)]
enum Failed {
    Own(Inner),
    Io(std::io::Error),
    Length,
}
impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "failed")
    }
}
impl Error for Failed {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Failed::Own(source) => Some(source),
            Failed::Io(source) => Some(source),
            Failed::Length => None,
        }
    }
}

#[derive(Debug)]
struct Sorted<T> {
    inner: Vec<T>,
}

impl<T: Ord> TryFrom<Vec<T>> for Sorted<T> {
    type Error = usize;
    fn try_from(vec: Vec<T>) -> Result<Sorted<T>, usize> {
        for i in 1..vec.len() {
            if vec[i - 1] > vec[i] {
                return Err(i);
            }
        }
        Ok(Sorted { inner: vec })
    }
}

impl<T: Ord, const N: usize> TryFrom<[T; N]> for Sorted<T> {
    type Error = usize;
    fn try_from(arr: [T; N]) -> Result<Sorted<T>, usize> {
        Vec::from(arr).try_into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Any(u8);

fn main() {
    let lent = [1u8, 2];
    let kept: Option<Vec<u8>> = Some(&lent[..]).map(ToOwned::to_owned);
    println!("{:?}", kept);
    let held = vec![7u8, 8];
    println!("{:?} {:?}", Bytes(Kept::Borrowed(&held)).into_owned(), Bytes::new_owned(vec![9].into()).into_owned());
    for relative in [true, false] {
        println!("{}", Arcs { raw: Cow::Borrowed(&held), relative, list: vec![1, 2] }.sum());
    }
    println!("{}", Arcs { raw: Cow::Owned(vec![]), relative: false, list: vec![] }.sum());
    let io = Failed::Io(std::io::Error::new(std::io::ErrorKind::Other, "wire"));
    for f in [Failed::Own(Inner), io, Failed::Length] {
        println!("{} {:?}", f, f.source().map(|s| s.to_string()));
    }
    println!("{:?} {:?} {:?}", Sorted::try_from([Any(3)]), Sorted::try_from([Any(1), Any(2)]).map(|s| s.inner.len()), Sorted::try_from(vec![Any(3), Any(1)]));
}
