//! A crate whose name Blood keeps for itself.
pub trait Shown {
    fn shown(&self) -> u32;
}
pub fn show<T: Clone + Shown>(t: &T) -> u32 {
    t.shown()
}
