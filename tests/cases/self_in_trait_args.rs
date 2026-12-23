// `impl Parser<Self> for u8`, as winnow writes the parsers that are a value they expect: `Self` in
// the trait arguments is the type the block is for, also in the default methods written for it.
use std::marker::PhantomData;
pub struct Value<F, O, O2> {
    pub parser: F,
    pub val: O2,
    pub marker: PhantomData<O>,
}
pub trait Parser<O> {
    fn tag(&self) -> u8;
    fn value<O2>(self, val: O2) -> Value<Self, O, O2>
    where
        Self: Sized,
    {
        Value { parser: self, val, marker: Default::default() }
    }
}
impl Parser<Self> for u8 {
    fn tag(&self) -> u8 {
        *self
    }
}
pub fn run() -> String {
    let v = 7u8.value(3u32);
    format!("{} {}", v.parser.tag(), v.val)
}
