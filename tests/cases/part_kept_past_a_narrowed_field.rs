//! Bytes in a field that is pointed at the rest while a part of them is still in use.
pub struct Serialize<'a> {
    bytes: &'a [u8],
}

impl<'a> Iterator for Serialize<'a> {
    type Item = &'a [u8];
    fn next(&mut self) -> Option<&'a [u8]> {
        if self.bytes.is_empty() {
            return None;
        }
        let at = self.bytes.iter().position(|b| *b == b' ');
        let (part, rest) = match at {
            Some(0) => self.bytes.split_at(1),
            Some(i) => self.bytes.split_at(i),
            None => (self.bytes, &[][..]),
        };
        self.bytes = rest;
        Some(part)
    }
}

pub struct Lines<'a> {
    left: &'a [u8],
    width: usize,
}

impl<'a> Lines<'a> {
    fn take(&mut self) -> Option<&'a [u8]> {
        if self.left.is_empty() {
            return None;
        }
        let (line, rest) = if self.left.len() > self.width {
            self.left.split_at(self.width)
        } else {
            (self.left, &[][..])
        };
        self.left = rest;
        Some(line)
    }
}

pub struct Cursor<'a> {
    remaining: &'a [u8],
    read: usize,
}

impl<'a> Cursor<'a> {
    fn read_exact(&mut self, count: usize) -> Result<&'a [u8], String> {
        match (self.remaining.get(..count), self.remaining.get(count..)) {
            (Some(result), Some(remaining)) => {
                self.remaining = remaining;
                self.read += count;
                Ok(result)
            }
            _ => Err("end".to_string()),
        }
    }
}

#[derive(Debug)]
pub struct Line<'a> {
    text: &'a [u8],
}

impl<'a> Line<'a> {
    fn new(text: &'a [u8]) -> Self {
        Line { text }
    }
}

pub struct Reader<'a> {
    remaining: &'a [u8],
    width: usize,
}

impl<'a> Iterator for Reader<'a> {
    type Item = Result<Line<'a>, u8>;
    fn next(&mut self) -> Option<Self::Item> {
        let rest = match self.remaining.get(self.width..) {
            None | Some([]) => {
                if self.remaining.is_empty() {
                    return None;
                }
                let line = Line::new(self.remaining);
                self.remaining = &[];
                return Some(Ok(line));
            }
            Some([b'\r', b'\n', rest @ ..]) | Some([b'\n', rest @ ..]) => rest,
            _ => return Some(Err(self.remaining[0])),
        };
        let line = Line::new(&self.remaining[..self.width]);
        self.remaining = rest;
        Some(Ok(line))
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let text = b"one two  three".to_vec();
    for part in (Serialize { bytes: &text }) {
        out.push_str(&format!("[{}]", String::from_utf8_lossy(part)));
    }
    let mut lines = Lines {
        left: &text,
        width: 5,
    };
    let first = lines.take();
    let second = lines.take();
    out.push_str(&format!(" {:?} {:?} {}", first, second, lines.left.len()));
    while let Some(l) = lines.take() {
        out.push_str(&format!(" {}", l.len()));
    }
    let mut cursor = Cursor {
        remaining: &text,
        read: 0,
    };
    let (one, two) = (cursor.read_exact(3), cursor.read_exact(4));
    out.push_str(&format!(
        " {:?} {:?} {:?} {}",
        one,
        two,
        cursor.read_exact(90),
        cursor.read
    ));
    let folded = b"abc\r\ndef\ngh".to_vec();
    for line in (Reader {
        remaining: &folded,
        width: 3,
    }) {
        out.push_str(&format!(" {:?}", line));
    }
    out
}
