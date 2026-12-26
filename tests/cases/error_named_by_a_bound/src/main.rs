//! `impl<T, E> FromDer<E> for SequenceOf<T> where T: FromDer<E>`, where the trait's parameter has a
//! default: only the bound and the trait name `E`, as in `asn1-rs`.
use std::fmt::{Debug, Display};

#[derive(Debug, PartialEq)]
pub enum Error {
    Short,
    Tag(u8),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "bad: {self:?}")
    }
}

pub trait FromDer<E = Error>: Sized {
    fn from_der(bytes: &[u8]) -> Result<(usize, Self), E>;
}

impl FromDer for u8 {
    fn from_der(bytes: &[u8]) -> Result<(usize, u8), Error> {
        match bytes.first() {
            Some(255) => Err(Error::Tag(255)),
            Some(b) => Ok((1, *b)),
            None => Err(Error::Short),
        }
    }
}

#[derive(Debug)]
pub struct SequenceOf<T> {
    items: Vec<T>,
}

impl<T, E> FromDer<E> for SequenceOf<T>
where
    T: FromDer<E>,
    E: From<Error> + Display + Debug,
{
    fn from_der(bytes: &[u8]) -> Result<(usize, Self), E> {
        let Some(count) = bytes.first() else {
            return Err(Error::Short.into());
        };
        let mut at = 1;
        let mut items = Vec::new();
        for _ in 0..*count {
            let (used, item) = T::from_der(&bytes[at..])?;
            at += used;
            items.push(item);
        }
        Ok((at, SequenceOf { items }))
    }
}

fn main() {
    let read: Result<(usize, SequenceOf<u8>), Error> = SequenceOf::from_der(&[2, 7, 8, 9]);
    println!("{read:?}");
    for bad in [&[3, 1][..], &[1, 255][..]] {
        match <SequenceOf<u8> as FromDer<Error>>::from_der(bad) {
            Ok((n, s)) => println!("{n} {}", s.items.len()),
            Err(e) => println!("{e}"),
        }
    }
}
