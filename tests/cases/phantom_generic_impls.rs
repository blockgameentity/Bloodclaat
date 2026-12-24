//! `Debug`, `Hash`, `Eq` and `Ord` written for a generic struct whose parameters stand only in
//! `PhantomData`, reached through wrappers that name them, as `glib`'s `TypedObjectRef<T, P>`.

use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

#[derive(Clone)]
struct Raw {
    at: u32,
}

struct Typed<T, P> {
    inner: Raw,
    imp: PhantomData<T>,
    parent: PhantomData<P>,
}

impl<T, P> std::fmt::Debug for Typed<T, P> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Typed").field("inner", &self.inner.at).finish()
    }
}

impl<T, P> Clone for Typed<T, P> {
    fn clone(&self) -> Self {
        Typed { inner: self.inner.clone(), imp: PhantomData, parent: PhantomData }
    }
}

impl<T, P> PartialEq for Typed<T, P> {
    fn eq(&self, other: &Self) -> bool {
        self.inner.at == other.inner.at
    }
}

impl<T, P> Eq for Typed<T, P> {}

impl<T, P> Hash for Typed<T, P> {
    fn hash<H>(&self, state: &mut H)
    where
        H: Hasher,
    {
        self.inner.at.hash(state)
    }
}

mod ffi {
    pub struct Button;
    pub struct Label;
}

struct Button {
    inner: Typed<ffi::Button, ()>,
}

struct Label {
    inner: Typed<ffi::Label, Button>,
}

macro_rules! wrapper {
    ($name:ident) => {
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.debug_struct(stringify!($name)).field("inner", &self.inner).finish()
            }
        }
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.inner == other.inner
            }
        }
        impl Eq for $name {}
        impl Hash for $name {
            fn hash<H: Hasher>(&self, state: &mut H) {
                Hash::hash(&self.inner, state);
            }
        }
    };
}

wrapper!(Button);
wrapper!(Label);

pub fn run() -> String {
    let typed = |at| Typed { inner: Raw { at }, imp: PhantomData, parent: PhantomData };
    let a = Button { inner: typed(1) };
    let b = Label { inner: Typed { inner: Raw { at: 2 }, imp: PhantomData, parent: PhantomData } };
    let mut set = HashSet::new();
    set.insert(Button { inner: a.inner.clone() });
    set.insert(Button { inner: Typed { inner: Raw { at: 1 }, imp: PhantomData, parent: PhantomData } });
    format!("{a:?} {b:?} {} {}\n", set.len(), set.contains(&a))
}
