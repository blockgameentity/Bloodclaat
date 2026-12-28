//@ gap: shown: a slice answered out of a `Cow` of this function that borrowed it
// The `Cow` of a local has a copy of the bytes, which ends with it, as in asn1-rs' TryFrom<Any> for &[u8].
use std::borrow::Cow;

struct Octets<'a> {
    data: Cow<'a, [u8]>,
}

fn octets(b: &[u8]) -> Result<Octets<'_>, u8> {
    if b.is_empty() { Err(1) } else { Ok(Octets { data: Cow::Borrowed(b) }) }
}

fn shown(b: &[u8]) -> Result<&[u8], u8> {
    let s = octets(b)?;
    match s.data {
        Cow::Borrowed(s) => Ok(s),
        Cow::Owned(_) => Err(9),
    }
}

fn main() {
    println!("{:?} {:?}", shown(&[1, 2]), shown(&[]));
}
