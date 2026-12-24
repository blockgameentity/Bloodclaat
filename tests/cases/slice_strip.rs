//! `strip_prefix` and `strip_suffix` of a slice, as a parser of bytes takes a mark off the front.

#[derive(Clone, Copy, PartialEq)]
struct Mark(u32);

fn sign(input: &[u8]) -> i64 {
    if let Some(rest) = input.strip_prefix(b"-") {
        -digits(rest.strip_suffix(b"ms").unwrap_or(rest))
    } else {
        match input.strip_prefix(b"+") {
            Some(number) => digits(number),
            None => input.strip_suffix(b"ms").map_or(0, digits) * 1000,
        }
    }
}

fn digits(input: &[u8]) -> i64 {
    let mut n = 0;
    for &b in input {
        n = n * 10 + i64::from(b - b'0');
    }
    n
}

pub fn run() -> String {
    let mut out = String::new();
    for text in [&b"-12ms"[..], b"+7", b"90ms", b""] {
        out.push_str(&format!("{}; ", sign(text)));
    }
    let marks = [Mark(1), Mark(2), Mark(3)];
    let left = marks.strip_prefix(&[Mark(1)]).map_or(9, |m| m.len());
    let none = marks.strip_suffix(&[Mark(1)]).is_none();
    format!("{out}{left} {none}")
}
