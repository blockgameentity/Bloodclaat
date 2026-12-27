use std::fmt::Debug;
use std::sync::Arc;

// A parameter of a `T: Copy` type given on to a function that keeps it.
struct Reader {
    bytes: Vec<u8>,
    at: usize,
}

impl Reader {
    fn next(&mut self) -> Option<u8> {
        let byte = self.bytes.get(self.at).copied();
        self.at += 1;
        byte
    }
}

fn read_all<R, E, F: FnOnce(&mut Reader) -> Result<R, E>>(bytes: &[u8], incomplete: E, read: F) -> Result<R, E> {
    let mut input = Reader { bytes: bytes.to_vec(), at: 0 };
    let result = read(&mut input)?;
    if input.at == input.bytes.len() { Ok(result) } else { Err(incomplete) }
}

fn nested<R, E: Copy + Debug, F: FnOnce(&mut Reader) -> Result<R, E>>(bytes: &[u8], error: E, read: F) -> Result<R, E> {
    let (first, rest) = bytes.split_first().ok_or(error)?;
    if *first != 7 {
        return Err(error);
    }
    read_all(rest, error, read)
}

// A shared list made of the slice of a list that was filled here.
struct Salt {
    kind: u8,
    bytes: Arc<[u8]>,
}

impl Salt {
    fn filled(kind: u8, len: usize) -> Salt {
        let mut made = vec![0u8; len];
        for (i, b) in made.iter_mut().enumerate() {
            *b = kind + i as u8;
        }
        Salt { kind, bytes: Arc::from(made.as_slice()) }
    }
}

// The one encoding a `'static` value answers of itself.
#[derive(Debug)]
pub struct Encoding {
    name: &'static str,
    bits: Vec<u32>,
}

pub trait HasEncoding: 'static {
    fn encoding(&'static self) -> &'static Encoding;
}

impl HasEncoding for Encoding {
    fn encoding(&'static self) -> &'static Encoding {
        self
    }
}

static PLAIN: Encoding = Encoding { name: "plain", bits: Vec::new() };

pub fn run() -> String {
    let mut out = String::new();
    let two = |r: &mut Reader| match (r.next(), r.next()) {
        (Some(a), Some(b)) => Ok(a as u32 * 256 + b as u32),
        _ => Err("short"),
    };
    out += &format!("{:?}\n", nested(&[7, 1, 2], "left over", two));
    out += &format!("{:?}\n", nested(&[7, 1, 2, 3], "left over", two));
    out += &format!("{:?}\n", nested(&[8, 1, 2, 3], "no tag", two));
    let salt = Salt::filled(3, 4);
    let again = Arc::clone(&salt.bytes);
    out += &format!("{} {:?} {}\n", salt.kind, again, salt.bytes.len());
    out += &format!("{} {}\n", PLAIN.encoding().name, PLAIN.encoding().bits.len());
    out
}
