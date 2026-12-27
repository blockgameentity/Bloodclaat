//! Constants of a struct with a long array of numbers as patterns, as `const-oid`'s `ObjectIdentifier` is matched on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Oid {
    length: u8,
    bytes: [u8; 39],
}

const fn oid(from: &[u8]) -> Oid {
    let mut bytes = [0; 39];
    let mut i = 0;
    while i < from.len() {
        bytes[i] = from[i];
        i += 1;
    }
    Oid { length: from.len() as u8, bytes }
}

const MD5: Oid = oid(&[42, 134, 72, 134, 247, 13, 1, 5, 3]);
const SHA1: Oid = oid(&[42, 134, 72, 134, 247, 13, 1, 5, 10]);

#[derive(Debug)]
enum Scheme {
    Md5,
    Sha1,
}

impl TryFrom<Oid> for Scheme {
    type Error = u8;
    fn try_from(of: Oid) -> Result<Self, u8> {
        match of {
            MD5 => Ok(Scheme::Md5),
            SHA1 => Ok(Scheme::Sha1),
            other => Err(other.length),
        }
    }
}

pub fn run() -> String {
    let near = oid(&[42, 134, 72, 134, 247, 13, 1, 5, 4]);
    format!("{:?} {:?} {:?} {:?}", Scheme::try_from(MD5), Scheme::try_from(SHA1), Scheme::try_from(near), Scheme::try_from(oid(&[1])))
}
