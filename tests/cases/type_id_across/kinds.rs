//! Ids of types, asked for in the crate that declares them.

use std::any::TypeId;

mod inner {
    pub mod held {
        pub struct Held;
        pub struct Other;
    }
}

pub use inner::held::{Held, Other};

#[derive(Clone, Copy, PartialEq)]
pub struct Kind(TypeId);

impl Kind {
    pub fn of<A: ?Sized + 'static>() -> Self {
        Kind(TypeId::of::<A>())
    }
}

/// The path written whole, where the other crate writes the re-export.
pub fn held() -> Kind {
    Kind::of::<inner::held::Held>()
}

pub fn path() -> Kind {
    Kind::of::<std::path::PathBuf>()
}

pub fn boxed() -> Kind {
    Kind::of::<Box<inner::held::Held>>()
}

/// A copy of its own that asks through another.
pub fn of_list<T: 'static>() -> Kind {
    Kind::of::<Vec<T>>()
}
