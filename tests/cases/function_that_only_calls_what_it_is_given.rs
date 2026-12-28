//! A function does nothing but give its input to a closure or a function it is given, as asn1-rs' `trace` and `trace_generic` without
//! their debug feature: the answer is what the closure made of the input, and outlives the call.

#[derive(Debug, Clone, PartialEq)]
enum Error {
    Short(usize),
    Tag(u8),
}

#[derive(Debug, Clone)]
struct Any<'a> {
    tag: u8,
    data: &'a [u8],
    name: Option<std::borrow::Cow<'a, [u8]>>,
}

type Parsed<'a, T> = Result<(&'a [u8], T), Error>;

fn trace_generic<F, I, O, E>(_msg: &str, _name: &str, f: F, input: I) -> Result<O, E>
where
    F: Fn(I) -> Result<O, E>,
{
    f(input)
}

fn trace<'a, T, F>(_msg: &str, f: F, input: &'a [u8]) -> Parsed<'a, T>
where
    F: Fn(&'a [u8]) -> Parsed<'a, T>,
{
    f(input)
}

fn any_of(bytes: &[u8]) -> Parsed<'_, Any<'_>> {
    if bytes.len() < 2 || bytes.len() < 2 + bytes[1] as usize {
        return Err(Error::Short(bytes.len()));
    }
    let (data, rest) = bytes[2..].split_at(bytes[1] as usize);
    Ok((rest, Any { tag: bytes[0], data, name: Some(std::borrow::Cow::Borrowed(&bytes[..1])) }))
}

trait FromBytes<'a>: Sized {
    fn from_bytes(bytes: &'a [u8]) -> Parsed<'a, Self>;
}

/// The types that are read by way of `Any`.
trait ByAny {}
impl ByAny for u16 {}
impl ByAny for Text<'_> {}

impl<'a, T> FromBytes<'a> for T
where
    T: TryFrom<Any<'a>, Error = Error> + ByAny,
{
    fn from_bytes(bytes: &'a [u8]) -> Parsed<'a, T> {
        trace_generic(
            core::any::type_name::<T>(),
            "from_bytes",
            |bytes| {
                let (rest, any) = trace(core::any::type_name::<T>(), any_of, bytes).map_err(|e| e)?;
                let value = any.try_into()?;
                Ok((rest, value))
            },
            bytes,
        )
    }
}

impl<'a, 'b> TryFrom<&'b Any<'a>> for u16 {
    type Error = Error;
    fn try_from(any: &'b Any<'a>) -> Result<Self, Error> {
        trace_generic(
            core::any::type_name::<u16>(),
            "number",
            |any| {
                if any.tag != 2 {
                    return Err(Error::Tag(any.tag));
                }
                Ok(any.data.iter().fold(0, |sum, b| sum * 256 + *b as u16))
            },
            any,
        )
    }
}

impl<'a> TryFrom<Any<'a>> for u16 {
    type Error = Error;
    fn try_from(any: Any<'a>) -> Result<Self, Error> {
        TryFrom::try_from(&any)
    }
}

#[derive(Debug)]
struct Text<'a>(&'a [u8]);

impl<'a> TryFrom<Any<'a>> for Text<'a> {
    type Error = Error;
    fn try_from(any: Any<'a>) -> Result<Self, Error> {
        if any.tag == 4 { Ok(Text(any.data)) } else { Err(Error::Tag(any.tag)) }
    }
}

fn main() {
    let bytes = [2, 2, 1, 5, 4, 3, 7, 8, 9, 6];
    let (rest, n) = u16::from_bytes(&bytes).unwrap();
    println!("{n} {rest:?}");
    let (rest, text) = Text::from_bytes(rest).unwrap();
    println!("{text:?} {rest:?}");
    println!("{:?} {:?}", u16::from_bytes(rest), u16::from_bytes(&bytes[4..]));
    println!("{:?}", any_of(&bytes).map(|(_, any)| any.name));
}
