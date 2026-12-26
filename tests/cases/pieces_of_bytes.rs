//! An iterator that cuts the bytes it holds as it goes, and leaves an empty list behind.
pub struct Pieces<'a> {
    bytes: &'a [u8],
}

fn odd(b: u8) -> bool {
    b < b'a'
}

impl<'a> Iterator for Pieces<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        if let Some((&first, remaining)) = self.bytes.split_first() {
            if odd(first) {
                self.bytes = remaining;
                Some("%")
            } else {
                for (i, &byte) in remaining.iter().enumerate() {
                    if odd(byte) {
                        let (same, remaining) = self.bytes.split_at(1 + i);
                        self.bytes = remaining;
                        return Some(unsafe { std::str::from_utf8_unchecked(same) });
                    }
                }
                let same = self.bytes;
                self.bytes = &[][..];
                Some(unsafe { std::str::from_utf8_unchecked(same) })
            }
        } else {
            None
        }
    }
}

pub fn run() -> String {
    let all: Vec<&str> = Pieces { bytes: b"ab cd  e" }.collect();
    format!("{all:?} {}", Pieces { bytes: b"" }.count())
}
