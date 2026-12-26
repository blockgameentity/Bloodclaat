// Functions that answer a closure over `&mut` parameters, each called where it is made, as time's
// Iso8601 parsers are: `Self::parse_date(parsed, &mut kind)(input)`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Unknown,
    Basic,
    Extended,
}

#[derive(Clone, Copy, Debug, Default)]
struct Parsed {
    year: Option<u16>,
    month: Option<u8>,
    hour: Option<u8>,
    kind: Option<Kind>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Error {
    Missing(&'static str),
    Trailing,
}

struct Item<'a, T>(&'a [u8], T);

fn digits(input: &[u8], n: usize) -> Option<Item<'_, u16>> {
    if input.len() < n || !input[..n].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let value = input[..n].iter().fold(0u16, |all, d| all * 10 + (d - b'0') as u16);
    Some(Item(&input[n..], value))
}

struct Format<const HOURS: u8>;

impl<const HOURS: u8> Format<HOURS> {
    fn date<'a>(parsed: &'a mut Parsed, kind: &'a mut Kind) -> impl FnMut(&[u8]) -> Result<&[u8], Error> + use<'a, HOURS> {
        move |input| {
            let Item(mut input, year) = digits(input, 4).ok_or(Error::Missing("year"))?;
            *kind = match input.first() {
                Some(b'-') => {
                    input = &input[1..];
                    Kind::Extended
                }
                _ => Kind::Basic,
            };
            let Item(input, month) = digits(input, 2).ok_or(Error::Missing("month"))?;
            *parsed = Parsed { year: Some(year), ..*parsed };
            parsed.month = Some(month as u8);
            Ok(input)
        }
    }

    fn time<'a>(parsed: &'a mut Parsed, kind: &'a mut Kind, dated: bool) -> impl FnMut(&[u8]) -> Result<&[u8], Error> + use<'a, HOURS> {
        move |mut input| {
            match input.first() {
                Some(b'T') => input = &input[1..],
                _ if dated => return Err(Error::Missing("T")),
                _ => {}
            }
            let Item(input, hour) = digits(input, 2).ok_or(Error::Missing("hour"))?;
            if hour as u8 >= HOURS {
                return Err(Error::Missing("hour in range"));
            }
            parsed.hour = Some(hour as u8);
            if *kind == Kind::Unknown {
                *kind = Kind::Basic;
            }
            Ok(input)
        }
    }
}

trait Parse {
    fn parse_into<'a>(&self, input: &'a [u8], parsed: &mut Parsed) -> Result<&'a [u8], Error>;

    fn parse(&self, input: &[u8]) -> Result<Parsed, Error> {
        let mut parsed = Parsed::default();
        if self.parse_into(input, &mut parsed)?.is_empty() { Ok(parsed) } else { Err(Error::Trailing) }
    }
}

impl<const HOURS: u8> Parse for Format<HOURS> {
    fn parse_into<'a>(&self, mut input: &'a [u8], parsed: &mut Parsed) -> Result<&'a [u8], Error> {
        let mut kind = Kind::Unknown;
        let mut dated = false;
        let mut first = None;
        match Self::date(parsed, &mut kind)(input) {
            Ok(rest) => {
                input = rest;
                dated = true;
            }
            Err(e) => {
                first.get_or_insert(e);
            }
        }
        match Self::time(parsed, &mut kind, dated)(input) {
            Ok(rest) => input = rest,
            Err(e) => {
                first.get_or_insert(e);
                if !dated {
                    return Err(first.unwrap());
                }
            }
        }
        parsed.kind = Some(kind);
        Ok(input)
    }
}

fn adding(total: &mut u32) -> impl FnMut(u32) + '_ {
    move |by| *total += by
}

fn main() {
    for text in ["2026-12T07", "202612T23", "2026-12", "09", "2026-1x", "x", "2026-12T07Z", "24"] {
        println!("{text} {:?}", Format::<24>.parse(text.as_bytes()));
    }
    println!("{:?}", Format::<12>.parse(b"13"));
    let mut total = 1;
    adding(&mut total)(2);
    adding(&mut total)(40);
    println!("{total}");
}
