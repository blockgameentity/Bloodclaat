//@ gap: measured: a slice given by value to a trait's function that makes a `Self`
//@ gap: other: a slice given by value to a trait's function that makes a `Self`
//@ gap: digit: a slice given by value to a trait's function that makes a `Self`
// An error that keeps the bytes it is made of, as nom's `Error<&[u8]>`. Text is kept.
#[derive(Debug)]
pub struct Error<I> {
    pub input: I,
    pub code: u8,
}
pub trait ParseError<I>: Sized {
    fn from_error_kind(input: I, kind: u8) -> Self;
    fn append(input: I, other: Self) -> Self;
}
impl<I> ParseError<I> for Error<I> {
    fn from_error_kind(input: I, kind: u8) -> Self {
        Error { input, code: kind }
    }
    fn append(_: I, other: Self) -> Self {
        other
    }
}
#[derive(Debug)]
pub struct At(usize);
impl<'a> ParseError<&'a [u8]> for At {
    fn from_error_kind(input: &'a [u8], _: u8) -> Self {
        At(input.len())
    }
    fn append(_: &'a [u8], other: Self) -> Self {
        other
    }
}
fn digit(input: &[u8]) -> Result<u8, Error<&[u8]>> {
    match input.first() {
        Some(b) if b.is_ascii_digit() => Ok(*b),
        _ => Err(ParseError::from_error_kind(input, 1)),
    }
}
pub trait Measured<I> {
    fn of(input: I) -> Self;
}
impl<'a> Measured<&'a [u8]> for At {
    fn of(input: &'a [u8]) -> Self {
        At(input.len())
    }
}
fn measured(input: &[u8]) -> At {
    At::of(input)
}
fn other(input: &[u8]) -> At {
    At::append(input, At(2))
}
fn letter(input: &str) -> Result<char, Error<&str>> {
    match input.chars().next() {
        Some(c) if c.is_alphabetic() => Ok(c),
        _ => Err(ParseError::from_error_kind(input, 2)),
    }
}
fn main() {
    let text = String::from("1b");
    println!("{:?} {:?}", letter(&text), letter("x"));
    println!("{:?} {:?}", digit(text.as_bytes()), digit(b"x"));
    println!("{:?} {:?}", other(b"x"), measured(b"abc"));
}
