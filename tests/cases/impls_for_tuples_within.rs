// Impls of one trait for a pair of anything and for a pair whose first is a pair, told apart in Rust by the
// trait's argument: nom's ErrorConvert.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Tag,
    Eof,
}

pub trait Convert<E> {
    fn convert(self) -> E;
}

impl<I> Convert<(I, Kind)> for ((I, usize), Kind) {
    fn convert(self) -> (I, Kind) {
        ((self.0).0, self.1)
    }
}

impl<I> Convert<((I, usize), Kind)> for (I, Kind) {
    fn convert(self) -> ((I, usize), Kind) {
        ((self.0, 0), self.1)
    }
}

impl Convert<()> for () {
    fn convert(self) {}
}

fn bits(input: &str) -> ((&str, usize), Kind) {
    (input, if input.is_empty() { Kind::Eof } else { Kind::Tag }).convert()
}

fn bytes(input: ((String, usize), Kind)) -> (String, Kind) {
    input.convert()
}

pub fn run() -> String {
    let ((text, at), kind) = bits("abc");
    let ((none, _), end) = bits("");
    let back = bytes((("xyz".to_string(), 3), Kind::Eof));
    ().convert();
    format!("{text} {at} {kind:?} {none:?} {end:?} {back:?}")
}
