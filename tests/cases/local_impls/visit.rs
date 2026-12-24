//! The traits, in a crate of their own.
pub trait Source {
    fn name(&mut self) -> Option<String>;
}

pub trait Visit {
    type Value;
    fn expecting(&self) -> String;
    fn visit<S: Source>(self, source: S) -> Result<Self::Value, String>;
}

pub trait Read: Sized {
    fn read<S: Source>(source: S) -> Result<Self, String>;
}
