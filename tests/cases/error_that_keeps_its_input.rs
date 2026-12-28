//! An error made of the input that it keeps, by a trait's function without `self`.
#[derive(Debug, Clone, PartialEq, Copy)]
pub enum ErrorKind {
    Tag,
    Alpha,
}
pub trait ParseError<I>: Sized {
    fn from_error_kind(input: I, kind: ErrorKind) -> Self;
    fn append(input: I, kind: ErrorKind, other: Self) -> Self;
    fn from_char(input: I, _: char) -> Self {
        Self::from_error_kind(input, ErrorKind::Alpha)
    }
    fn or(self, other: Self) -> Self {
        other
    }
}
#[derive(Debug, PartialEq)]
pub struct Error<I> {
    pub input: I,
    pub code: ErrorKind,
}
impl<I> ParseError<I> for Error<I> {
    fn from_error_kind(input: I, kind: ErrorKind) -> Self {
        Error { input, code: kind }
    }
    fn append(_: I, _: ErrorKind, other: Self) -> Self {
        other
    }
}
impl<I> ParseError<I> for (I, ErrorKind) {
    fn from_error_kind(input: I, kind: ErrorKind) -> Self {
        (input, kind)
    }
    fn append(_: I, _: ErrorKind, other: Self) -> Self {
        other
    }
}
#[derive(Debug)]
pub enum Own {
    At(usize),
    Other,
}
impl<'a> ParseError<&'a [u8]> for Own {
    fn from_error_kind(input: &'a [u8], _: ErrorKind) -> Self {
        Own::At(input.len())
    }
    fn append(_: &'a [u8], _: ErrorKind, other: Self) -> Self {
        other
    }
}
impl<I> ParseError<I> for () {
    fn from_error_kind(_: I, _: ErrorKind) {}
    fn append(_: I, _: ErrorKind, _: ()) {}
}
fn tag<'a, E: ParseError<&'a str>>(input: &'a str, t: &str) -> Result<(&'a str, &'a str), E> {
    if input.starts_with(t) {
        Ok((&input[t.len()..], &input[..t.len()]))
    } else {
        Err(E::from_error_kind(input, ErrorKind::Tag))
    }
}
pub fn run() -> String {
    let text = String::from("hello");
    let a = tag::<Error<&str>>(&text, "he");
    let b = tag::<Error<&str>>(&text, "x");
    let c =
        tag::<(&str, ErrorKind)>(&text, "x").map_err(|e| e.or(ParseError::from_char("own", 'c')));
    let d = tag::<()>(&text, "y");
    let g = Own::Other;
    format!("{g:?} {a:?} {b:?} {c:?} {d:?}")
}
