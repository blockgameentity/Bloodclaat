//! A part of an owned value looked at beside a slice that the function answers, as parse_reasons of x509-parser does.
use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq)]
pub struct BitStringObject<'a> {
    pub data: &'a [u8],
}

#[derive(Debug, Clone, PartialEq)]
pub enum Content<'a> {
    Boolean(bool),
    BitString(u8, BitStringObject<'a>),
    OctetString(&'a [u8]),
    Sequence(Vec<Object<'a>>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Object<'a> {
    pub tag: u8,
    pub raw: Option<Cow<'a, [u8]>>,
    pub content: Content<'a>,
}

#[derive(Debug, PartialEq)]
pub struct ReasonFlags {
    pub flags: u16,
}

fn parse_reasons<'a>(rem: &'a [u8], obj: Object<'a>) -> Result<(&'a [u8], ReasonFlags), u8> {
    if let Content::BitString(_, b) = obj.content {
        let flags = b.data.iter().rev().fold(0, |acc, x| (acc << 8) | (x.reverse_bits() as u16));
        Ok((rem, ReasonFlags { flags }))
    } else {
        Err(4)
    }
}

fn main() {
    let bytes = [1u8, 2, 3, 4, 5];
    let obj = |content| Object { tag: 3, raw: None, content };
    println!("{:?}", parse_reasons(&bytes[3..], obj(Content::BitString(0, BitStringObject { data: &bytes[..2] }))));
    println!("{:?}", parse_reasons(&bytes[3..], obj(Content::Sequence(vec![]))));
}
