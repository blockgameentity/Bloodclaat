//! A function that is not translated answers nothing, so it lends nothing: what hands on a part of its answer passes the check,
//! as the callers of asn1-rs' `OptTaggedParser::parse_der`.
//@ gap: call to core::any::type_name
use std::fmt::Debug;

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
    format!("{:?}", version(&bytes))
}
