//! Stands in for the crate of that name, whose traits' methods a derive writes.

pub trait Marked {
    fn only_a_derive_writes_this() {}
}
