// One of two constants of bytes of different lengths, picked by a match, as rustls' convert_sec1_to_pkcs8.
#[derive(Clone, Copy, PartialEq)]
pub enum Scheme {
    P256,
    P384,
    Other,
}

const PREFIX_P256: &[u8] = b"\x02\x01\x00\
      \x30\x13";
const PREFIX_P384: &[u8] = b"\x02\x01\x00\x07\
      \x30\x10\x22";

fn wrap(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut out = vec![a.len() as u8];
    out.extend_from_slice(a);
    out.extend_from_slice(b);
    out
}

pub fn convert(scheme: Scheme, der: &[u8]) -> Vec<u8> {
    let prefix = match scheme {
        Scheme::P256 => &PREFIX_P256,
        Scheme::P384 => &PREFIX_P384,
        _ => unreachable!(),
    };
    wrap(prefix, der)
}

pub fn run() -> String {
    format!("{:?} {:?} {}", convert(Scheme::P256, &[1]), convert(Scheme::P384, &[]), Scheme::Other == Scheme::P256)
}
