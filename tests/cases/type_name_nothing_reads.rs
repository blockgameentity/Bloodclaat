//! The name of a type given for a parameter that nothing reads, as asn1-rs gives it to `trace_generic` in the `from_der` that a
//! blanket gives each type, and `Err::convert` of nom named as a value.
use std::borrow::Cow;
use std::fmt::{Debug, Display};

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    Short,
    BadTag(u8),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fail<E> {
    Error(E),
    Failure(E),
}

impl<E> Fail<E> {
    pub fn map<E2, F: FnOnce(E) -> E2>(self, f: F) -> Fail<E2> {
        match self {
            Fail::Error(e) => Fail::Error(f(e)),
            Fail::Failure(e) => Fail::Failure(f(e)),
        }
    }

    pub fn convert<F>(e: Fail<F>) -> Self
    where
        E: From<F>,
    {
        e.map(Into::into)
    }
}

pub type ParseResult<'a, T, E = Error> = Result<(&'a [u8], T), Fail<E>>;

#[derive(Debug, Clone)]
pub struct Any<'a> {
    pub tag: u8,
    pub data: &'a [u8],
}

pub trait FromDer<'a, E = Error>: Sized {
    fn from_der(bytes: &'a [u8]) -> ParseResult<'a, Self, E>;
}

pub trait CheckDerConstraints {
    fn check_constraints(any: &Any) -> Result<(), Error>;
}

pub trait DerAutoDerive {}

fn trace_generic<F, I, O, E>(_msg: &str, _fname: &str, f: F, input: I) -> Result<O, E>
where
    F: Fn(I) -> Result<O, E>,
{
    f(input)
}

fn trace<'a, T, E, F>(_msg: &str, f: F, input: &'a [u8]) -> ParseResult<'a, T, E>
where
    F: Fn(&'a [u8]) -> ParseResult<'a, T, E>,
{
    f(input)
}

fn parse_der_any(bytes: &[u8]) -> ParseResult<'_, Any<'_>> {
    if bytes.len() < 2 || bytes.len() < 2 + bytes[1] as usize {
        return Err(Fail::Error(Error::Short));
    }
    let end = 2 + bytes[1] as usize;
    Ok((&bytes[end..], Any { tag: bytes[0], data: &bytes[2..end] }))
}

impl<'a, T, E> FromDer<'a, E> for T
where
    T: TryFrom<Any<'a>, Error = E>,
    T: CheckDerConstraints,
    T: DerAutoDerive,
    E: From<Error> + Display + Debug,
{
    fn from_der(bytes: &'a [u8]) -> ParseResult<'a, T, E> {
        trace_generic(
            core::any::type_name::<T>(),
            "T::from_der",
            |bytes| {
                let (i, any) = trace(core::any::type_name::<T>(), parse_der_any, bytes).map_err(Fail::convert)?;
                <T as CheckDerConstraints>::check_constraints(&any).map_err(|e| Fail::Error(e.into()))?;
                let result = any.try_into().map_err(Fail::Error)?;
                Ok((i, result))
            },
            bytes,
        )
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Oid<'a> {
    asn1: Cow<'a, [u8]>,
    relative: bool,
}

impl<'a> TryFrom<Any<'a>> for Oid<'a> {
    type Error = Error;
    fn try_from(any: Any<'a>) -> Result<Self, Error> {
        TryFrom::try_from(&any)
    }
}

impl<'a, 'b> TryFrom<&'b Any<'a>> for Oid<'a> {
    type Error = Error;
    fn try_from(any: &'b Any<'a>) -> Result<Self, Error> {
        Ok(Oid { asn1: Cow::Borrowed(any.data), relative: false })
    }
}

impl CheckDerConstraints for Oid<'_> {
    fn check_constraints(any: &Any) -> Result<(), Error> {
        if any.tag == 6 { Ok(()) } else { Err(Error::BadTag(any.tag)) }
    }
}

impl DerAutoDerive for Oid<'_> {}

#[derive(Debug)]
struct Mapping<'a> {
    from: Oid<'a>,
    to: Oid<'a>,
}

impl<'a> FromDer<'a> for Mapping<'a> {
    fn from_der(bytes: &'a [u8]) -> ParseResult<'a, Self> {
        let (rest, any) = parse_der_any(bytes)?;
        let (i, from) = Oid::from_der(any.data)?;
        let (_, to) = Oid::from_der(i)?;
        Ok((rest, Mapping { from, to }))
    }
}

fn main() {
    println!("{:?}", Oid::from_der(&[6, 2, 1, 2, 9]));
    println!("{:?}", Mapping::from_der(&[48, 7, 6, 2, 1, 2, 6, 1, 3, 7]));
    println!("{:?}", Mapping::from_der(&[48, 4, 5, 2, 1, 2]).map(|(_, m)| m.to));
}
