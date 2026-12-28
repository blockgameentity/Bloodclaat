// A parsed item lends the rest of the input and its value sets a field of a `&mut` parameter, as the `time` crate reads dates.
struct Item<'a, T>(&'a [u8], T);
impl<'a, T> Item<'a, T> {
    fn consume_value(self, f: impl FnOnce(T) -> Option<()>) -> Option<&'a [u8]> {
        f(self.1)?;
        Some(self.0)
    }
    fn consume_whole(self, f: impl FnOnce(T) -> Option<()>) -> Option<&'a [u8]> {
        f(self.1)?;
        Some(self.0)
    }
}
#[derive(Default, Debug)]
struct Parsed { hour: Option<i8>, minute: Option<i8> }
impl Parsed {
    fn set_hour(&mut self, value: i8) -> Option<()> { if value > 23 { return None; } self.hour = Some(value); Some(()) }
    fn set_minute(&mut self, value: i8) -> Option<()> { if value > 59 { return None; } self.minute = Some(value); Some(()) }
}
#[derive(Clone, Copy)]
enum Sign { Negative, Positive }
fn sign(input: &[u8]) -> Option<Item<'_, Sign>> {
    match input {
        [b'-', rest @ ..] => Some(Item(rest, Sign::Negative)),
        [b'+', rest @ ..] => Some(Item(rest, Sign::Positive)),
        _ => None,
    }
}
fn two(input: &[u8]) -> Option<Item<'_, u8>> {
    match input {
        [a @ b'0'..=b'9', b @ b'0'..=b'9', rest @ ..] => Some(Item(rest, (a - b'0') * 10 + (b - b'0'))),
        _ => None,
    }
}
fn minute<'a>(input: &'a [u8], parsed: &mut Parsed) -> Option<&'a [u8]> {
    let rest = two(input)?.consume_value(|value| parsed.set_minute(value as i8))?;
    let _ = parsed.set_hour(0);
    Some(rest)
}
fn offset<'a>(input: &'a [u8], parsed: &mut Parsed) -> Result<&'a [u8], &'static str> {
    let Item(input, sign) = sign(input).ok_or("sign")?;
    let mut input = two(input)
        .and_then(|item| item.consume_value(|hour| parsed.set_hour(match sign { Sign::Negative => -(hour as i8), Sign::Positive => hour as i8 })))
        .ok_or("hour")?;
    match two(input) {
        Some(Item(new_input, min)) => {
            input = new_input;
            parsed.set_minute(match sign { Sign::Negative => -(min as i8), Sign::Positive => min as i8 }).ok_or("minute")?;
        }
        None => {
            let _ = parsed.set_minute(0);
        }
    }
    Ok(input)
}

#[derive(Debug, Clone)]
struct Whole { hour: Option<i8>, zone: Option<String> }
impl Whole {
    fn with_hour(self, value: i8) -> Option<Self> { if value > 23 { return None; } Some(Self { hour: Some(value), ..self }) }
    fn set_hour(&mut self, value: i8) -> Option<()> { *self = self.clone().with_hour(value)?; Some(()) }
}
// The setter puts another value in the place of the whole.
fn hour_or_none<'a>(input: &'a [u8], whole: &mut Whole) -> Result<&'a [u8], &'static str> {
    let mut input = two(input).and_then(|item| item.consume_whole(|hour| whole.set_hour(hour as i8))).ok_or("hour")?;
    match two(input) {
        Some(Item(new_input, hour)) => {
            input = new_input;
            whole.set_hour(hour as i8).ok_or("second")?;
        }
        None => {
            whole.set_hour(0);
        }
    }
    Ok(input)
}

fn main() {
    for text in ["-0530Z", "+07x", "+99", "0530", "-0199"] {
        let mut parsed = Parsed::default();
        let left = offset(text.as_bytes(), &mut parsed).map(|rest| String::from_utf8_lossy(rest).into_owned());
        println!("{text} {left:?} {parsed:?}");
    }
    let mut parsed = Parsed::default();
    println!("{:?} {:?}", minute(b"42.", &mut parsed), parsed);
    println!("{:?} {:?}", minute(b"77.", &mut parsed), parsed);
    for text in ["0712", "09", "10x", "99", "0133"] {
        let mut whole = Whole { hour: None, zone: Some(String::from("UTC")) };
        let left = hour_or_none(text.as_bytes(), &mut whole).map(|rest| rest.len());
        println!("{text} {left:?} {whole:?}");
    }
}
