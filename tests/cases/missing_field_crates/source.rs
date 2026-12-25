

pub trait Fail {
    fn missing(name: &'static str) -> Self;
}

pub trait Visit<'de> {
    fn none(self) -> u32;
}

pub trait Source<'de> {
    type Error: Fail;
    fn get<V: Visit<'de>>(self, visitor: V) -> Result<u32, Self::Error>;
    fn option<V: Visit<'de>>(self, visitor: V) -> Result<u32, Self::Error>;
}

pub trait Want<'de>: Sized {
    fn want<S: Source<'de>>(source: S) -> Result<Self, S::Error>;
}

impl<'de> Want<'de> for u32 {
    fn want<S: Source<'de>>(source: S) -> Result<u32, S::Error> {
        source.get(Nothing)
    }
}

pub struct Nothing;

impl<'de> Visit<'de> for Nothing {
    fn none(self) -> u32 {
        7
    }
}

impl<'de> Want<'de> for bool {
    fn want<S: Source<'de>>(source: S) -> Result<bool, S::Error> {
        Ok(source.option(Nothing)? == 7)
    }
}

