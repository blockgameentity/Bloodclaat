//! A blanket impl has the error of another trait's impl for its own parameter: `impl<T, E> FromDer<E> for T where T: TryFrom<Any, Error
//! = E>`, as asn1-rs has. The trait gives that parameter a default, which is not what each type has.

#[derive(Debug, Clone, PartialEq)]
enum Error {
    Short(usize),
    Tag(u8),
}

#[derive(Debug, Clone, PartialEq)]
enum OtherError {
    Name(u8),
    Der(Error),
}

impl From<Error> for OtherError {
    fn from(e: Error) -> Self {
        OtherError::Der(e)
    }
}

#[derive(Debug, Clone)]
struct Any<'a> {
    tag: u8,
    data: &'a [u8],
}

#[derive(Debug, Clone, PartialEq)]
enum Fail<E> {
    Error(E),
}

fn any_of(bytes: &[u8]) -> Result<(&[u8], Any<'_>), Error> {
    if bytes.len() < 2 || bytes.len() < 2 + bytes[1] as usize {
        return Err(Error::Short(bytes.len()));
    }
    let (data, rest) = bytes[2..].split_at(bytes[1] as usize);
    Ok((rest, Any { tag: bytes[0], data }))
}

trait FromDer<'a, E = Error>: Sized {
    fn from_der(bytes: &'a [u8]) -> Result<(&'a [u8], Self), Fail<E>>;
}

trait Checked {
    fn check(any: &Any) -> Result<(), Error>;
}
trait ByAny {}

impl<'a, T, E> FromDer<'a, E> for T
where
    T: TryFrom<Any<'a>, Error = E>,
    T: Checked + ByAny,
    E: From<Error>,
{
    fn from_der(bytes: &'a [u8]) -> Result<(&'a [u8], T), Fail<E>> {
        let (rest, any) = any_of(bytes).map_err(|e| Fail::Error(e.into()))?;
        <T as Checked>::check(&any).map_err(|e| Fail::Error(e.into()))?;
        let value = any.try_into().map_err(Fail::Error)?;
        Ok((rest, value))
    }
}

#[derive(Debug)]
struct Number(u16);
impl ByAny for Number {}
impl Checked for Number {
    fn check(any: &Any) -> Result<(), Error> {
        if any.tag == 2 { Ok(()) } else { Err(Error::Tag(any.tag)) }
    }
}
impl<'a> TryFrom<Any<'a>> for Number {
    type Error = Error;
    fn try_from(any: Any<'a>) -> Result<Self, Error> {
        if any.data.len() > 2 {
            return Err(Error::Short(any.data.len()));
        }
        Ok(Number(any.data.iter().fold(0, |sum, b| sum * 256 + *b as u16)))
    }
}

#[derive(Debug)]
struct Params<'a>(&'a [u8]);
impl ByAny for Params<'_> {}
impl Checked for Params<'_> {
    fn check(any: &Any) -> Result<(), Error> {
        if any.tag == 4 { Ok(()) } else { Err(Error::Tag(any.tag)) }
    }
}
impl<'a> TryFrom<Any<'a>> for Params<'a> {
    type Error = OtherError;
    fn try_from(any: Any<'a>) -> Result<Self, OtherError> {
        if any.data.first() == Some(&0) { Err(OtherError::Name(0)) } else { Ok(Params(any.data)) }
    }
}

fn both(bytes: &[u8]) -> Result<(Number, Params<'_>), OtherError> {
    let (rest, n) = Number::from_der(bytes).map_err(|Fail::Error(e)| OtherError::from(e))?;
    let (_, p) = Params::from_der(rest).map_err(|Fail::Error(e)| e)?;
    Ok((n, p))
}

fn main() {
    println!("{:?}", both(&[2, 1, 7, 4, 2, 5, 6]));
    println!("{:?}", both(&[2, 1, 7, 4, 2, 0, 6]));
    println!("{:?}", both(&[2, 1, 7, 5, 2, 0, 6]));
    println!("{:?}", both(&[3, 1, 7]));
}
