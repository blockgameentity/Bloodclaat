struct Byte(u8);

impl std::fmt::Debug for Byte {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut bytes = [0u8; 10];
        let mut len = 0;
        for (i, mut b) in core::ascii::escape_default(self.0).enumerate() {
            if i >= 2 && b'a' <= b && b <= b'f' {
                b -= 32;
            }
            bytes[len] = b;
            len += 1;
        }
        write!(f, "{}", core::str::from_utf8(&bytes[..len]).unwrap())
    }
}

fn main() {
    for b in [0u8, 9, 10, 13, 34, 39, 92, 97, 126, 127, 171, 255] {
        println!("{:?}", Byte(b));
    }
    for c in ['a', '\'', '"', '\\', '\n', '\t', '\r', '\0', '\u{1}', '\u{301}', 'ß', '\u{200b}'] {
        println!("{}", c.escape_debug());
    }
}
