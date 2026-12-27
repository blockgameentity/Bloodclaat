//! An iterator that cuts what it yields off the bytes it keeps, as percent-encoding's.
pub struct AsciiSet {
    mask: [u32; 4],
}

impl AsciiSet {
    const fn contains(&self, byte: u8) -> bool {
        let chunk = self.mask[byte as usize / 32];
        let mask = 1 << (byte as usize % 32);
        (chunk & mask) != 0
    }
    fn should_percent_encode(&self, byte: u8) -> bool {
        !byte.is_ascii() || self.contains(byte)
    }
}

static SPACES: AsciiSet = AsciiSet { mask: [!0, 1 | 1 << 5, 0, 1 << 31] };

#[inline]
pub fn percent_encode_byte(byte: u8) -> &'static str {
    static TABLE: &[u8; 9] = b"%20%25%C3";
    let index = match byte { b' ' => 0, b'%' => 3, _ => 6 };
    unsafe { std::str::from_utf8_unchecked(&TABLE[index..index + 3]) }
}

#[derive(Clone)]
pub struct PercentEncode<'a> {
    bytes: &'a [u8],
    ascii_set: &'static AsciiSet,
}

impl<'a> Iterator for PercentEncode<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        if let Some((&first_byte, remaining)) = self.bytes.split_first() {
            if self.ascii_set.should_percent_encode(first_byte) {
                self.bytes = remaining;
                Some(percent_encode_byte(first_byte))
            } else {
                for (i, &byte) in remaining.iter().enumerate() {
                    if self.ascii_set.should_percent_encode(byte) {
                        let (unchanged_slice, remaining) = self.bytes.split_at(1 + i);
                        self.bytes = remaining;
                        return Some(unsafe { std::str::from_utf8_unchecked(unchanged_slice) });
                    }
                }
                let unchanged_slice = self.bytes;
                self.bytes = &[][..];
                Some(unsafe { std::str::from_utf8_unchecked(unchanged_slice) })
            }
        } else {
            None
        }
    }
}

pub fn run() -> String {
    let encoded = PercentEncode { bytes: b"a b%c", ascii_set: &SPACES };
    let parts: Vec<&str> = encoded.clone().collect();
    let mut rest = encoded;
    rest.next();
    format!("{} {:?} {}", parts.concat(), parts, rest.map(|p| p.len()).sum::<usize>())
}
