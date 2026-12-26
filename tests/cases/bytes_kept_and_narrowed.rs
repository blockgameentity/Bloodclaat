//! The bytes of a text that a struct with a derived `Default` keeps and narrows as it is walked, as
//! anstream's `StrippedStr`.

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Words<'s> {
    bytes: &'s [u8],
    seen: usize,
}

impl<'s> Words<'s> {
    fn new(data: &'s str) -> Self {
        Self { bytes: data.as_bytes(), seen: 0 }
    }
}

fn next_word<'s>(bytes: &mut &'s [u8], seen: &mut usize) -> Option<&'s str> {
    let start = bytes.iter().position(|b| *b != b' ').unwrap_or(bytes.len());
    let (_, rest) = bytes.split_at(start);
    *bytes = rest;
    let end = bytes.iter().position(|b| *b == b' ').unwrap_or(bytes.len());
    let (word, rest) = bytes.split_at(end);
    *bytes = rest;
    if word.is_empty() {
        return None;
    }
    *seen += 1;
    std::str::from_utf8(word).ok()
}

impl<'s> Iterator for Words<'s> {
    type Item = &'s str;

    fn next(&mut self) -> Option<&'s str> {
        next_word(&mut self.bytes, &mut self.seen)
    }
}

pub fn run() -> String {
    let text = String::from("  one two  caf\u{e9} ");
    let mut words = Words::new(&text);
    let mut out = format!("{:?}", words.next());
    let rest = words.clone();
    for w in words {
        out.push_str(&format!(" [{w}]"));
    }
    out.push_str(&format!(" {} {}", rest.seen, rest.bytes.len()));
    out.push_str(&format!(" {} {:?}", Words::default() == Words::new(""), Words::default().next()));
    out
}
