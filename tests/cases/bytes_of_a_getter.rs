// A method that answers the bytes of a text its struct lends, as toml_parser's `Raw::as_bytes`: what
// it is called for is a list of bytes, not the text.
#[derive(Clone, Copy)]
pub struct Raw<'i> {
    raw: &'i str,
    at: usize,
}

impl<'i> Raw<'i> {
    pub fn as_str(&self) -> &'i str {
        self.raw
    }
    pub fn as_bytes(&self) -> &'i [u8] {
        self.raw.as_bytes()
    }
    pub fn len(&self) -> usize {
        self.raw.len()
    }
}

fn comment(raw: Raw<'_>) -> Option<usize> {
    let s = raw.as_bytes();
    if s.first() != Some(&b'#') {
        return None;
    }
    s.iter().position(|b| *b == b'\r')
}

fn last(raw: Raw<'_>) -> u8 {
    let last_byte = raw.as_bytes()[raw.at + raw.len() - 1];
    last_byte
}

fn offset(part: &[u8], whole: &[u8]) -> usize {
    whole.len() - part.len()
}

fn main() {
    let raw = Raw { raw: "# né\r!", at: 0 };
    println!("{:?} {} {}", comment(raw), last(raw), raw.as_str());
    println!("{:?}", comment(Raw { raw: "", at: 0 }));
    for (i, b) in raw.as_bytes().iter().enumerate() {
        if *b > 127 {
            println!("{i} {}", offset(&raw.as_str().as_bytes()[i..], raw.as_bytes()));
        }
    }
}
