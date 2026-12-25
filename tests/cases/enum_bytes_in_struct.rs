// An enum over borrowed bytes, taken by value and kept in a struct, as serde's `Unexpected` in
// serde_json's `JsonUnexpected`.
use std::fmt;

#[derive(Clone, Copy, PartialEq)]
enum Seen<'a> {
    Bytes(&'a [u8]),
    Number(u32),
    Str(&'a str),
    Unit,
}

struct Told<'a>(Seen<'a>);

impl<'a> fmt::Display for Told<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.0 {
            Seen::Bytes(b) => write!(f, "{} bytes from {}", b.len(), b[0]),
            Seen::Number(n) => write!(f, "number {n}"),
            Seen::Str(s) => write!(f, "str {s}"),
            Seen::Unit => f.write_str("unit"),
        }
    }
}

fn tell(seen: Seen, wanted: &str) -> String {
    format!("saw {}, wanted {wanted}", Told(seen))
}

trait Report {
    fn report(seen: Seen, wanted: &str) -> Self;
}

struct Message(String);

impl Report for Message {
    fn report(seen: Seen, wanted: &str) -> Message {
        Message(tell(seen, wanted))
    }
}

fn main() {
    let text = vec![7u8, 8, 9];
    println!("{}", tell(Seen::Bytes(&text[1..]), "text"));
    println!("{}", tell(Seen::Number(4), "bytes"));
    println!("{} {}", tell(Seen::Str("s"), "unit"), tell(Seen::Unit, "str"));
    println!("{}", Message::report(Seen::Bytes(&text), "a map").0);
    println!("{}", text.len());
}
