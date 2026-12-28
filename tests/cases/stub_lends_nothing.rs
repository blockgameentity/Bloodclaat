//! A function that is not translated answers nothing, so it lends nothing: what hands on a part of its answer passes the check,
//! as the callers of asn1-rs' `OptTaggedParser::parse_der`, and what lent it a value of its own, as `TryFrom<Any>` of `TaggedValue`.
//@ gap: call to core::any::type_name
use std::fmt::Debug;

#[derive(Clone, Debug)]
struct Any<'a> {
    tag: u32,
    data: &'a [u8],
    name: Vec<u8>,
}

#[derive(Debug)]
struct Held<'a> {
    value: &'a [u8],
    name: &'static str,
}

impl<'a> TryFrom<Any<'a>> for Held<'a> {
    type Error = String;

    fn try_from(any: Any<'a>) -> Result<Self, String> {
        Held::try_from(&any)
    }
}

impl<'a, 'b> TryFrom<&'b Any<'a>> for Held<'a> {
    type Error = String;

    fn try_from(any: &'b Any<'a>) -> Result<Self, String> {
        if any.tag == 0 {
            return Err(String::from_utf8_lossy(&any.name).to_string());
        }
        Ok(Held { value: any.data, name: std::any::type_name::<Any>() })
    }
}

impl<'a> Held<'a> {
    fn first(any: &Any<'a>) -> Option<Held<'a>> {
        any.data.first().map(|_| Held { value: &any.data[1..], name: std::any::type_name::<Any>() })
    }

    fn of(any: Any<'a>) -> Option<Held<'a>> {
        Held::first(&any)
    }
}

struct Parser {
    tag: u32,
}

impl Parser {
    fn parse<'a, T: Debug, F>(&self, bytes: &'a [u8], read: F) -> Result<(&'a [u8], Option<T>), String>
    where
        F: Fn(u32, &'a [u8]) -> Result<(&'a [u8], T), String>,
    {
        if bytes.is_empty() {
            return Err(std::any::type_name::<T>().to_string());
        }
        let (rest, found) = read(self.tag, bytes)?;
        Ok((rest, Some(found)))
    }
}

fn version(bytes: &[u8]) -> Result<(&[u8], u8), String> {
    let (rest, found) = Parser { tag: 2 }.parse(bytes, |_, data| Ok((&data[1..], data[0])))?;
    Ok((rest, found.unwrap_or(1)))
}

pub fn run() -> String {
    let bytes = [1u8, 2, 3];
    let any = Any { tag: 1, data: &bytes, name: vec![110, 111] };
    let held = Held::try_from(any.clone());
    format!("{:?} {held:?} {:?}", version(&bytes), Held::of(any))
}
