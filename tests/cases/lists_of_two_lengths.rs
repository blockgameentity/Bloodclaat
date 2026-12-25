// A `match` whose arms lend fixed lists of different lengths where a slice is wanted, as regex's
// tables of the ASCII classes.
#[derive(Clone, Copy)] enum Kind { Alnum, Alpha, Ascii, Blank }
fn class(kind: Kind) -> impl Iterator<Item = (char, char)> {
    let slice: &'static [(u8, u8)] = match kind {
        Kind::Alnum => &[(b'0', b'9'), (b'A', b'Z'), (b'a', b'z')],
        Kind::Alpha => &[(b'A', b'Z'), (b'a', b'z')],
        Kind::Ascii => &[(b'\x00', b'\x7F')],
        Kind::Blank => &[(b'\t', b'\t'), (b' ', b' ')],
    };
    slice.iter().map(|&(s, e)| (s as char, e as char))
}
fn bytes(kind: Kind) -> Vec<(u8, u8)> {
    let slice: &'static [(u8, u8)] = match kind {
        Kind::Alnum => &[(1, 2), (3, 4), (5, 6)],
        Kind::Alpha => &[(1, 2), (3, 4)],
        _ => &[],
    };
    slice.to_vec()
}
pub fn run() -> String {
    let mut out = String::new();
    for kind in [Kind::Alnum, Kind::Alpha, Kind::Ascii, Kind::Blank] {
        for (s, e) in class(kind) { out.push(s); out.push(e); }
        out.push_str(&format!("{:?};", bytes(kind)));
    }
    out
}
