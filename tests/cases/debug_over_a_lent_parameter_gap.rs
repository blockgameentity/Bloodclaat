//! `Debug` of a struct that gives a `&mut T` to one with an `Option<T>`, as tower's `Ready`.
//@ gap: formatting a generic type given a reference to a type parameter
use std::fmt;

pub struct Oneshot<T> {
    inner: Option<T>,
}

impl<T: fmt::Debug> fmt::Debug for Oneshot<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Oneshot").field("inner", &self.inner).finish()
    }
}

pub struct Ready<'a, T>(Oneshot<&'a mut T>);

impl<'a, T> Ready<'a, T> {
    pub fn new(service: &'a mut T) -> Self {
        Self(Oneshot { inner: Some(service) })
    }
}

impl<T: fmt::Debug> fmt::Debug for Ready<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_tuple("Ready").field(&self.0).finish()
    }
}

fn main() {
    let mut n = 4u8;
    println!("{:?}", Ready::new(&mut n));
}
