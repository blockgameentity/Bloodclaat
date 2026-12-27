// `impl TryInto<Length>` given a `Length`: what never fails, though `Length` has conversions of its own, as der's
// `Header::new` and password-hash's `add_str`.
use std::convert::TryFrom;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Length(u32);

#[derive(Debug)]
struct Overflow;

impl TryFrom<u32> for Length {
    type Error = Overflow;
    fn try_from(len: u32) -> Result<Length, Overflow> {
        if len < 1000 { Ok(Length(len)) } else { Err(Overflow) }
    }
}
impl TryFrom<usize> for Length {
    type Error = Overflow;
    fn try_from(len: usize) -> Result<Length, Overflow> {
        u32::try_from(len).map_err(|_| Overflow)?.try_into()
    }
}
impl TryFrom<Length> for usize {
    type Error = Overflow;
    fn try_from(len: Length) -> Result<usize, Overflow> {
        len.0.try_into().map_err(|_| Overflow)
    }
}

#[derive(Debug)]
struct Header {
    tag: u8,
    length: Length,
}

impl Header {
    fn new(tag: u8, length: impl TryInto<Length>) -> Result<Self, String> {
        let length = length.try_into().map_err(|_| "too long".to_string())?;
        Ok(Self { tag, length })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Value<'a>(&'a str);

impl<'a> TryFrom<&'a str> for Value<'a> {
    type Error = String;
    fn try_from(text: &'a str) -> Result<Self, String> {
        if text.contains(',') { Err(format!("a comma in {text}")) } else { Ok(Value(text)) }
    }
}
impl<'a> TryFrom<Value<'a>> for u32 {
    type Error = String;
    fn try_from(value: Value<'a>) -> Result<u32, String> {
        value.0.parse().map_err(|_| format!("no number: {}", value.0))
    }
}

fn add<'a>(into: &mut String, value: impl TryInto<Value<'a>>) -> Result<(), String> {
    let value = value.try_into().map_err(|_| "bad value".to_string())?;
    into.push_str(value.0);
    into.push(';');
    Ok(())
}

fn main() {
    println!("{:?} {:?}", Header::new(1, Length(5000)), Header::new(2, 12u32));
    println!("{:?} {:?}", Header::new(3, 1200usize), usize::try_from(Length(7)).unwrap());
    let mut text = String::new();
    println!("{:?} {:?} {:?}", add(&mut text, Value("a,b")), add(&mut text, "12"), add(&mut text, "1,2"));
    println!("{text} {:?} {:?}", u32::try_from(Value("12")), u32::try_from(Value("x")));
}
