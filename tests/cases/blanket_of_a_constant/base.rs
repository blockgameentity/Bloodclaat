//! A trait of one constant that a blanket gives to every type with another trait, beside types with
//! their own, as der's `FixedTag` over `Sequence`; and a blanket over that one with a method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tag { Integer, Sequence, Context(u8) }

pub trait FixedTag {
    const TAG: Tag;
    const NAME: &'static str = "plain";
}

pub trait Sequence<'a>: Sized {
    fn fields(&self) -> usize;
}

impl<'a, S> FixedTag for S
where
    S: Sequence<'a>,
{
    const TAG: Tag = Tag::Sequence;
    const NAME: &'static str = "sequence";
}

impl FixedTag for u32 {
    const TAG: Tag = Tag::Integer;
}

pub trait Tagged {
    fn tag(&self) -> Tag;
}

impl<T: FixedTag> Tagged for T {
    fn tag(&self) -> Tag { T::TAG }
}

pub struct Pair(pub u32, pub u32);

impl<'a> Sequence<'a> for Pair {
    fn fields(&self) -> usize { 2 }
}

pub fn accepts<T: FixedTag>(tag: Tag) -> bool { T::TAG == tag }

pub fn describe<T: FixedTag>(_of: &T) -> String { format!("{}:{:?}", T::NAME, T::TAG) }

/// A type with arguments, and a list, get the traits in the same way.
pub struct Holder<T> { pub value: T, pub mode: u8 }

impl<'a, T: FixedTag> Sequence<'a> for Holder<T> {
    fn fields(&self) -> usize { self.mode as usize }
}

impl<T> FixedTag for Vec<T> {
    const TAG: Tag = Tag::Context(9);
}
