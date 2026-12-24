//! A source that writes one method itself and has the rest written for it.
use de::{forward, Source, Visit};

pub struct Error;
pub type Result<T> = std::result::Result<T, Error>;

pub struct Key<'a> {
    pub at: &'a mut u32,
}

impl<'a> Source for Key<'a> {
    type Error = Error;

    fn any<V: Visit>(self, visitor: V) -> Result<V::Value> {
        *self.at += 10;
        Ok(visitor.visit(*self.at))
    }

    forward! { unit name }
}
