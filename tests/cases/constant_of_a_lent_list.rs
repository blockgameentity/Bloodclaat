//@ gap-beside: impl Tagged: implementation of Tagged for a reference
// A constant that a trait has for `&[u8]` beside another for `Vec<T>` and one for any `&T`, asked for by
// name and within a value updated: T::TAG in asn1-rs' TaggedParser<Implicit, &[u8]>.
use std::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tag(pub u32);

impl Tag {
    pub const Octets: Tag = Tag(4);
    pub const Sequence: Tag = Tag(16);
}

pub trait Tagged {
    const TAG: Tag;
}

impl<T: Tagged> Tagged for &T {
    const TAG: Tag = T::TAG;
}

impl Tagged for &[u8] {
    const TAG: Tag = Tag::Octets;
}

impl Tagged for u32 {
    const TAG: Tag = Tag(2);
}

impl<T> Tagged for Vec<T> {
    const TAG: Tag = Tag::Sequence;
}

pub trait Check {
    fn check(tag: u32) -> Result<Tag, String>;
}

pub struct Parser<T>(PhantomData<T>);

impl<T: Tagged> Check for Parser<T> {
    fn check(tag: u32) -> Result<Tag, String> {
        let want = Holder { tag: T::TAG, more: tag };
        if want.tag == Tag(want.more) { Ok(want.tag) } else { Err(format!("{:?}", want.tag)) }
    }
}

#[derive(Debug)]
struct Holder {
    tag: Tag,
    more: u32,
}

fn bytes(of: Holder) -> (Tag, Holder) {
    (<&[u8] as Tagged>::TAG, Holder { tag: <&[u8]>::TAG, ..of })
}

pub fn run() -> String {
    format!(
        "{:?} {:?} {:?} {:?}",
        bytes(Holder { tag: Tag(1), more: 3 }),
        <Parser<Vec<u8>> as Check>::check(4),
        <Parser<u32> as Check>::check(2),
        <Parser<&u32> as Check>::check(2)
    )
}
