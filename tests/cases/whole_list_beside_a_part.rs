// A branch that is all of a list beside one that is a part of it: idna's verify_dns_length, where the text's
// bytes stand in a local, and asn1-rs' Oid::iter, whose bytes are a `Cow`.
use std::borrow::Cow;

fn without_dot(name: &str, trailing: bool) -> Option<usize> {
    let bytes = name.as_bytes();
    let rest = if let Some(without) = bytes.strip_suffix(b".") {
        if !trailing {
            return None;
        }
        without
    } else {
        bytes
    };
    if rest.len() > 9 {
        return None;
    }
    Some(rest.split(|b| *b == b'.').map(|label| label.len()).max().unwrap_or(0) * 100 + rest.len())
}

pub struct Oid<'a> {
    asn1: Cow<'a, [u8]>,
    relative: bool,
}

impl Oid<'_> {
    fn widest(&self) -> (usize, usize) {
        let bytes = if self.relative {
            &self.asn1
        } else if self.asn1.is_empty() {
            &[]
        } else {
            &self.asn1[1..]
        };
        bytes.iter().fold((0, 0), |(max, cur), c| if c >> 7 == 0 { (max.max(cur + 7), 0) } else { (max, cur + 7) })
    }
}

pub fn run() -> String {
    let oid = |bytes: &'static [u8], relative| Oid { asn1: Cow::Borrowed(bytes), relative };
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
        without_dot("ab.c.", true),
        without_dot("ab.c.", false),
        without_dot("abc.de", false),
        without_dot("abcdefghij", true),
        oid(&[0x81, 0x82, 3, 4], true).widest(),
        oid(&[0x81, 0x82, 3, 4], false).widest(),
        oid(&[], false).widest(),
        Oid { asn1: Cow::Owned(vec![0x90, 1]), relative: true }.widest()
    )
}
