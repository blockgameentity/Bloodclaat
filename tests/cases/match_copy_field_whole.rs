use std::fmt;
#[derive(Clone, Copy)]
enum Seen<'a> { Nothing, Text(&'a str), Number(u64) }
impl fmt::Display for Seen<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self { Seen::Nothing => f.write_str("nothing"), Seen::Text(t) => write!(f, "text {t}"), Seen::Number(n) => write!(f, "number {n}") }
    }
}
struct Wrap<'a>(Seen<'a>);
impl fmt::Display for Wrap<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Seen::Nothing => f.write_str("null"),
            Seen::Number(n) => write!(f, "int {n}"),
            other => fmt::Display::fmt(&other, f),
        }
    }
}
fn main() {
    let word = String::from("ab");
    for w in [Wrap(Seen::Nothing), Wrap(Seen::Text(&word)), Wrap(Seen::Number(7))] {
        println!("{w} {w}");
    }
}
