// The bytes between two ends of a text, in a tuple with what was cut off: uuid's `InvalidUuid::into_err`.
fn cut(s: &str) -> (&str, usize, bool) {
    let (part, offset, simple) = match s.as_bytes() {
        [b'{', s @ .., b'}'] => (s, 1, false),
        [b'u', b'r', b'n', b':', s @ ..] => (s, "urn:".len(), false),
        s => (s, 0, true),
    };
    let part = unsafe { std::str::from_utf8_unchecked(part) };
    (part, offset, simple)
}

fn dashes(s: &str) -> usize {
    let (part, offset, simple) = match s.as_bytes() {
        [b'{', s @ .., b'}'] => (s, 1, false),
        s => (s, 0, true),
    };
    let part = unsafe { std::str::from_utf8_unchecked(part) };
    let mut n = if simple { 100 } else { 0 };
    for (index, c) in part.char_indices() {
        if c == '-' {
            n += index + offset;
        }
    }
    n
}

fn main() {
    for s in ["{ab-c}", "urn:x", "plain-", "{", ""] {
        println!("{:?} {}", cut(s), dashes(s));
    }
}
