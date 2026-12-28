//! A parser with a state of its own whose trait has the input for a type parameter, as nom's `Parser` that x509-parser writes for
//! its X509ExtensionParser.
#[derive(Debug, Clone, PartialEq)]
pub enum Fail<E> {
    Error(E),
}

pub type IResult<I, O, E> = Result<(I, O), Fail<E>>;

pub trait Parser<I, O, E> {
    fn parse(&mut self, input: I) -> IResult<I, O, E>;
}

impl<'a, I, O, E, F> Parser<I, O, E> for F
where
    F: FnMut(I) -> IResult<I, O, E> + 'a,
{
    fn parse(&mut self, i: I) -> IResult<I, O, E> {
        self(i)
    }
}

#[derive(Debug, PartialEq)]
pub struct Extension<'a> {
    pub oid: &'a [u8],
    pub value: &'a [u8],
    pub deep: bool,
}

pub trait FromDer<'a, E>: Sized {
    fn from_der(i: &'a [u8]) -> IResult<&'a [u8], Self, E>;
}

#[derive(Clone, Copy, Debug)]
pub struct ExtensionParser {
    deep: bool,
}

impl ExtensionParser {
    pub const fn new() -> Self {
        ExtensionParser { deep: true }
    }
    pub const fn with_deep(self, deep: bool) -> Self {
        ExtensionParser { deep }
    }
}

impl<'a> FromDer<'a, u8> for Extension<'a> {
    fn from_der(i: &'a [u8]) -> IResult<&'a [u8], Self, u8> {
        ExtensionParser::new().parse(i)
    }
}

fn split(i: &[u8], at: usize) -> IResult<&[u8], &[u8], u8> {
    if i.len() < at { Err(Fail::Error(1)) } else { Ok((&i[at..], &i[..at])) }
}

impl<'a> Parser<&'a [u8], Extension<'a>, u8> for ExtensionParser {
    fn parse(&mut self, input: &'a [u8]) -> IResult<&'a [u8], Extension<'a>, u8> {
        let (i, oid) = split(input, 2)?;
        let (i, value) = split(i, 1)?;
        Ok((i, Extension { oid, value, deep: self.deep }))
    }
}

fn main() {
    let bytes = [1u8, 2, 3, 4];
    println!("{:?} {:?}", Extension::from_der(&bytes), Extension::from_der(&bytes[2..]));
    let mut p = ExtensionParser::new().with_deep(false);
    println!("{:?}", p.parse(&bytes));
}
