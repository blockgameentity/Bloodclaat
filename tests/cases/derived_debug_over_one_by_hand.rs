// A derived `Debug` over a type whose `Debug` is written by hand and moves a slice on, and a `Display` that
// writes it, as webpki's `KeyUsage` and `Error`.
use std::fmt;

struct Decoder<'a> {
    encoded: &'a [u8],
}

impl<'a> Decoder<'a> {
    fn next(&mut self) -> Option<usize> {
        let mut cur = 0;
        for (i, byte) in self.encoded.iter().enumerate() {
            cur = (cur << 7) + usize::from(byte & 0x7f);
            if byte & 0x80 > 0 {
                continue;
            }
            self.encoded = &self.encoded[i + 1..];
            return Some(cur);
        }
        None
    }
}

#[derive(Clone, Copy)]
struct Purpose {
    oid: &'static [u8],
}

impl fmt::Debug for Purpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Purpose(")?;
        let mut decoder = Decoder { encoded: self.oid };
        while let Some(part) = decoder.next() {
            write!(f, ".{part}")?;
        }
        write!(f, ")")
    }
}

#[derive(Clone, Copy, Debug)]
enum Extended {
    Required(Purpose),
    IfPresent(Purpose),
}

#[derive(Clone, Copy, Debug)]
struct Usage {
    inner: Extended,
}

#[derive(Debug)]
enum Failure {
    Missing(Usage),
    Other(u8),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

fn main() {
    let usage = Usage { inner: Extended::Required(Purpose { oid: &[43, 6, 0x84, 0x37] }) };
    println!("{:?}", usage);
    println!("{:?}", Usage { inner: Extended::IfPresent(Purpose { oid: &[1] }) });
    println!("{} {}", Failure::Missing(usage), Failure::Other(3));
    println!("{:?}", Failure::Missing(usage));
}
