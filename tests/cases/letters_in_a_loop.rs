// A loop that matches ranges of what a reader gives and leaves with `break`, as webpki's is_valid_dns_id.
#[derive(Debug, PartialEq)]
pub struct EndOfInput;

pub struct Reader<'a> {
    input: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn read_byte(&mut self) -> Result<u8, EndOfInput> {
        match self.input.get(self.i) {
            Some(b) => {
                self.i += 1;
                Ok(*b)
            }
            None => Err(EndOfInput),
        }
    }
    fn at_end(&self) -> bool {
        self.i == self.input.len()
    }
}

pub fn valid(name: &[u8], first_may_be_dot: bool) -> bool {
    let mut input = Reader { input: name, i: 0 };
    let mut length = 0;
    let mut hyphen = false;
    let mut first = true;
    if input.at_end() {
        return first_may_be_dot;
    }
    loop {
        const MAX: usize = 5;
        match input.read_byte() {
            Ok(b'-') => {
                if length == 0 {
                    return false;
                }
                hyphen = true;
                length += 1;
                if length > MAX {
                    return false;
                }
            }
            Ok(b'0'..=b'9') => {
                hyphen = false;
                length += 1;
            }
            Ok(b'a'..=b'z') | Ok(b'A'..=b'Z') | Ok(b'_') => {
                hyphen = false;
                length += 1;
                if length > MAX {
                    return false;
                }
            }
            Ok(b'.') => {
                if length == 0 && (!first_may_be_dot || !first) || hyphen {
                    return false;
                }
                length = 0;
            }
            _ => {
                return false;
            }
        }
        first = false;
        if input.at_end() {
            break;
        }
    }
    length != 0
}

pub fn run() -> String {
    let all: [&[u8]; 8] = [b"a.b", b"-a", b"a-.b", b"abcdef", b".a", b"a_9Z.b0", b"a b", b"a."];
    let found: Vec<(bool, bool)> = all.iter().map(|n| (valid(n, true), valid(n, false))).collect();
    format!("{found:?} {}", valid(b"", true))
}
