// An error whose `Debug`, written by hand, steps an iterator that makes its bytes a part of themselves, as
// webpki's does with its OidDecoder, seen as a `dyn Error` and shown there.
use std::error::Error;
use std::fmt;

struct Decoder<'a> {
    encoded: &'a [u8],
}

impl Iterator for Decoder<'_> {
    type Item = usize;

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
        let decoder = Decoder { encoded: self.oid };
        for (i, part) in decoder.enumerate() {
            if i > 0 {
                write!(f, ".")?;
            }
            write!(f, "{part}")?;
        }
        write!(f, ")")
    }
}

#[derive(Clone, Debug)]
enum Fault {
    Expired,
    Missing(Purpose),
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl Error for Fault {}

fn check(n: u32) -> Result<u32, Box<dyn Error>> {
    match n {
        0 => Err(Box::new(Fault::Expired)),
        1 => Err(Box::new(Fault::Missing(Purpose { oid: &[43, 6, 1, 0x85, 5, 7] }))),
        _ => Ok(n),
    }
}

fn main() {
    println!("{:?}", Fault::Missing(Purpose { oid: &[1, 2] }));
    for n in 0..3 {
        match check(n) {
            Ok(n) => println!("fine {n}"),
            Err(e) => println!("{e} {e:?}"),
        }
    }
}
