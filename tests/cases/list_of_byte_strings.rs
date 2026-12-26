//! Byte strings of different lengths in one list: each is a `&[u8; N]` of its own that goes in as a
//! `&[u8]`, given to a function, kept in a field, and in an array.
struct Parts<'a> { all: Vec<&'a [u8]> }

fn total(parts: Vec<&[u8]>) -> usize { parts.iter().map(|p| p.len()).sum() }

fn joined(parts: &[&[u8]]) -> Vec<u8> { parts.concat() }

fn spaced(parts: &[&[u8]], sep: &[u8]) -> Vec<u8> { parts.join(sep) }

fn dotted(parts: &[&[u8]]) -> Vec<u8> { parts.join(&b'.') }

pub fn run() -> String {
    let list: Vec<&[u8]> = vec![b"ab", b"c"];
    let kept = Parts { all: vec![b"xyz", b"", &[7, 8]] };
    let own = vec![1u8, 2];
    let mixed: Vec<&[u8]> = vec![&own, b"q"];
    format!(
        "{} {:?} {:?} {:?} {:?} {:?} {:?}",
        total(vec![b"ab", b"c"]),
        list,
        kept.all,
        joined(&[b"no", b"!"]),
        mixed,
        spaced(&[b"a", b"", b"cd"], b", "),
        dotted(&[b"x", b"yz"])
    )
}
