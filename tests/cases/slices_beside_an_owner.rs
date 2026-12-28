//! A slice of the input that a function answers beside a header it was lent, where the header owns memory and is answered with the
//! slice, as parse_ber_any and parse_der_any of asn1-rs and wrap_any of der-parser do.
use std::borrow::Cow;

#[derive(Debug, Clone)]
pub enum Fail {
    Short,
    Deep,
}

pub type ParseResult<'a, T> = Result<(&'a [u8], T), Fail>;

#[derive(Clone, Debug, PartialEq)]
pub enum Length {
    Definite(usize),
    Indefinite,
}

#[derive(Clone, Debug)]
pub struct Header<'a> {
    pub tag: u8,
    pub length: Length,
    pub raw_tag: Option<Cow<'a, [u8]>>,
}

impl<'a> Header<'a> {
    fn from_ber(i: &'a [u8]) -> ParseResult<'a, Header<'a>> {
        if i.len() < 2 {
            return Err(Fail::Short);
        }
        let length = if i[1] == 128 { Length::Indefinite } else { Length::Definite(i[1] as usize) };
        Ok((&i[2..], Header { tag: i[0], length, raw_tag: Some(Cow::Borrowed(&i[..1])) }))
    }
}

#[derive(Debug, Clone)]
pub struct Any<'a> {
    pub header: Header<'a>,
    pub data: &'a [u8],
}

impl<'a> Any<'a> {
    pub fn new(header: Header<'a>, data: &'a [u8]) -> Self {
        Any { header, data }
    }
}

fn take(n: usize) -> impl Fn(&[u8]) -> ParseResult<'_, &[u8]> {
    move |i: &[u8]| if i.len() < n { Err(Fail::Short) } else { Ok((&i[n..], &i[..n])) }
}

pub trait GetObjectContent {
    fn get_object_content<'a>(i: &'a [u8], hdr: &'_ Header, max_depth: usize) -> ParseResult<'a, &'a [u8]>;
}

pub struct BerParser;
pub struct DerParser;

impl GetObjectContent for BerParser {
    fn get_object_content<'a>(i: &'a [u8], hdr: &'_ Header, max_depth: usize) -> ParseResult<'a, &'a [u8]> {
        let start_i = i;
        let (i, _) = skip(i, hdr, max_depth)?;
        let len = start_i.len() - i.len();
        let (content, i) = start_i.split_at(len);
        if hdr.length == Length::Indefinite {
            let len = content.len();
            assert!(len >= 2);
            Ok((i, &content[..len - 2]))
        } else {
            Ok((i, content))
        }
    }
}

impl GetObjectContent for DerParser {
    fn get_object_content<'a>(i: &'a [u8], hdr: &'_ Header, _max_depth: usize) -> ParseResult<'a, &'a [u8]> {
        match hdr.length {
            Length::Definite(l) => take(l)(i),
            Length::Indefinite => Err(Fail::Deep),
        }
    }
}

fn skip<'a>(i: &'a [u8], hdr: &Header, max_depth: usize) -> ParseResult<'a, bool> {
    if max_depth == 0 {
        return Err(Fail::Deep);
    }
    match hdr.length {
        Length::Definite(l) => {
            if l == 0 && hdr.tag == 0 {
                return Ok((i, true));
            }
            let (i, _) = take(l)(i)?;
            Ok((i, false))
        }
        Length::Indefinite => {
            let mut i = i;
            loop {
                let (i2, header2) = Header::from_ber(i)?;
                let (i3, eoc) = skip(i2, &header2, max_depth - 1)?;
                if eoc {
                    return Ok((i3, true));
                }
                i = i3;
            }
        }
    }
}

fn parse_ber_any(input: &[u8]) -> ParseResult<'_, Any<'_>> {
    let (i, header) = Header::from_ber(input)?;
    let (i, data) = BerParser::get_object_content(i, &header, 8)?;
    Ok((i, Any { header, data }))
}

fn parse_der_any(input: &[u8]) -> ParseResult<'_, Any<'_>> {
    let (i, header) = Header::from_ber(input)?;
    let (i, data) = DerParser::get_object_content(i, &header, 8)?;
    Ok((i, Any { header, data }))
}

fn content<'a>(i: &'a [u8], hdr: &Header, max_depth: usize) -> ParseResult<'a, &'a [u8]> {
    let start_i = i;
    let (i, _) = skip(i, hdr, max_depth)?;
    let (content, i) = start_i.split_at(start_i.len() - i.len());
    Ok((i, content))
}

fn wrap(i: &[u8], tag: u8, length: Length) -> ParseResult<'_, usize> {
    let header = Header { tag, length, raw_tag: None };
    let (rem, i) = content(i, &header, 8)?;
    let any = Any::new(header, i);
    let n = any.data.len() + any.header.tag as usize;
    Ok((rem, n))
}

fn named<'a>(i: &'a [u8], hdr: &Header) -> ParseResult<'a, &'a [u8]> {
    match hdr.tag {
        2 => Ok((i, b"default")),
        3 => Ok((i, b"")),
        _ => Ok((&i[1..], &i[..1])),
    }
}

fn parse_named(input: &[u8]) -> ParseResult<'_, Any<'_>> {
    let (i, header) = Header::from_ber(input)?;
    let (i, data) = named(i, &header)?;
    Ok((i, Any { header, data }))
}

fn main() {
    // An answer that is a constant's lies nowhere in the input.
    println!("{:?} {:?} {:?}", parse_named(&[2, 1, 7]), parse_named(&[3, 1, 7]), parse_named(&[4, 1, 7, 8]));
    let bytes = [48u8, 128, 2, 1, 7, 0, 0, 9];
    println!("{:?}", parse_ber_any(&bytes));
    println!("{:?} {:?}", parse_der_any(&bytes[2..]), parse_der_any(&bytes[1..]));
    println!("{:?}", wrap(&bytes[2..], 4, Length::Definite(3)));
}
