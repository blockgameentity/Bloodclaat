//! What a method of a trait takes by value goes into its answer, beside a number, and an answer
//! that shares what `Self` holds: the way parsers make their errors and take their input apart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Digit,
    Many,
}

pub trait ParseError<I>: Sized {
    fn from_kind(input: I, kind: Kind) -> Self;
    fn append(input: I, kind: Kind, other: Self) -> Self;
}

#[derive(Debug, PartialEq)]
pub struct Error<I> {
    pub input: I,
    pub code: Kind,
}

impl<I> ParseError<I> for Error<I> {
    fn from_kind(input: I, kind: Kind) -> Self {
        Error { input, code: kind }
    }
    fn append(_: I, _: Kind, other: Self) -> Self {
        other
    }
}

impl<I> ParseError<I> for (I, Kind) {
    fn from_kind(input: I, kind: Kind) -> Self {
        (input, kind)
    }
    fn append(input: I, kind: Kind, _: Self) -> Self {
        (input, kind)
    }
}

pub trait Take: Sized {
    fn take(&self, count: usize) -> Self;
    fn take_split(&self, count: usize) -> (Self, Self);
}

impl<'a> Take for &'a [u8] {
    fn take(&self, count: usize) -> Self {
        &self[0..count]
    }
    fn take_split(&self, count: usize) -> (Self, Self) {
        let (a, b) = self.split_at(count);
        (b, a)
    }
}

impl<'a> Take for &'a str {
    fn take(&self, count: usize) -> Self {
        &self[..count]
    }
    fn take_split(&self, count: usize) -> (Self, Self) {
        let (a, b) = self.split_at(count);
        (b, a)
    }
}

pub trait AsBytes {
    fn as_bytes(&self) -> &[u8];
}

impl AsBytes for str {
    fn as_bytes(&self) -> &[u8] {
        self.as_ref()
    }
}

impl<'a> AsBytes for &'a [u8] {
    fn as_bytes(&self) -> &[u8] {
        *self
    }
}

pub trait CallOnce<A> {
    type Output;
    fn call_once(self, arg: A) -> Self::Output;
}

pub struct Skip(usize);

impl CallOnce<Vec<u8>> for Skip {
    type Output = Vec<u8>;
    fn call_once(self, mut arg: Vec<u8>) -> Vec<u8> {
        arg.drain(..self.0);
        arg
    }
}

pub struct Pair;

impl CallOnce<String> for Pair {
    type Output = (String, usize);
    fn call_once(self, arg: String) -> (String, usize) {
        let n = arg.len();
        (arg, n)
    }
}

fn call<A, F: CallOnce<A>>(f: F, arg: A) -> F::Output {
    f.call_once(arg)
}

fn digits<I: Take + Clone, E: ParseError<I>>(input: I, n: usize, ok: bool) -> Result<(I, I), E> {
    if ok {
        Ok(input.take_split(n))
    } else {
        let e = E::from_kind(input.clone(), Kind::Digit);
        Err(E::append(input.take(n), Kind::Many, e))
    }
}

fn sum<T: AsBytes + ?Sized>(t: &T) -> u32 {
    t.as_bytes().iter().map(|b| *b as u32).sum()
}

pub fn run() -> String {
    let a: Result<(&str, &str), Error<&str>> = digits("12x", 2, true);
    let b: Result<(&str, &str), Error<&str>> = digits("12x", 2, false);
    let c: Result<(&str, &str), (&str, Kind)> = digits("12x", 1, false);
    let list = [1u8, 2, 3];
    let bytes = &list[..];
    let d = bytes.take(2);
    let (e, rest) = bytes.take_split(1);
    let f = call(Skip(1), list.to_vec());
    let g = call(Pair, String::from("x"));
    format!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {} {}", f, g, a, b, c, d, e, rest, sum("ab"), sum(&&list[..]))
}
