//@ blood-panics
// The slice that `raw_of` answers is that of a borrowed `Cow` in the header, a copy here that ends with the header: Blood stops.
use std::borrow::Cow;

pub struct Header<'a> {
    pub tag: u8,
    pub raw: Cow<'a, [u8]>,
}

fn header(i: &[u8]) -> Result<(&[u8], Header<'_>), u8> {
    if i.is_empty() {
        return Err(1);
    }
    Ok((&i[1..], Header { tag: i[0], raw: Cow::Borrowed(&i[..1]) }))
}

fn raw_of<'a>(i: &'a [u8], hdr: &Header<'a>) -> Result<(&'a [u8], &'a [u8]), u8> {
    if hdr.tag == 9 {
        return Ok((i, b"nine"));
    }
    match hdr.raw {
        Cow::Borrowed(b) => Ok((i, b)),
        Cow::Owned(_) => Err(hdr.tag),
    }
}

fn parse(i: &[u8]) -> Result<(&[u8], &[u8]), u8> {
    let (i, h) = header(i)?;
    let (rest, raw) = raw_of(i, &h)?;
    Ok((rest, raw))
}

fn main() {
    println!("{:?}", parse(&[9, 2, 3]));
    println!("{:?}", parse(&[1, 2, 3]));
}
