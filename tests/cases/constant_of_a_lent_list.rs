//! A constant of a struct with a `Cow` over a slice, borrowed from a list of numbers written in place, as
//! oid_registry's `Oid`: the list is copied, and says itself what its numbers are.
use std::borrow::Cow;

#[derive(Clone, PartialEq, Debug)]
pub struct Oid<'a> { asn1: Cow<'a, [u8]>, relative: bool }

impl<'a> Oid<'a> {
    pub const fn new(asn1: Cow<'a, [u8]>) -> Oid<'a> { Oid { asn1, relative: false } }
    fn own(&self) -> bool { matches!(self.asn1, Cow::Owned(_)) }
}

pub const PKCS9: Oid<'static> = Oid::new(Cow::Borrowed(&[42, 134, 72]));
pub const LOCAL: Oid<'static> = Oid { asn1: Cow::Borrowed(&[1, 2]), relative: true };

pub fn run() -> String {
    let made = Oid::new(Cow::Owned(vec![42, 134, 72]));
    let near: Oid = Oid::new(Cow::Borrowed(&[7, 200]));
    format!("{} {} {} {} {:?} {}", PKCS9.own(), made.own(), PKCS9 == made, LOCAL.relative, near.asn1, LOCAL.asn1.len())
}
