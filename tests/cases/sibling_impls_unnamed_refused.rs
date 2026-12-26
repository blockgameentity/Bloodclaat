//! A call through a parameter that does not say which pointer the trait is for: Blood has one impl
//! for them all, so it is named rather than given to whichever sibling is at hand.
//@ gap: use of impl FromHeld for a type parameter (one of several for arguments that differ), which is not translated
struct List;
struct Array;

trait FromHeld<P>: Sized {
    fn count(v: &[Self]) -> u32;
}

trait Flat: Copy {}

#[derive(Clone, Copy)]
struct One;

impl Flat for One {}

impl<T: Flat> FromHeld<*mut List> for T {
    fn count(v: &[T]) -> u32 {
        v.len() as u32
    }
}

impl<T: Flat> FromHeld<*mut Array> for T {
    fn count(v: &[T]) -> u32 {
        v.len() as u32 + 100
    }
}

fn any<P, T: FromHeld<P>>(v: &[T]) -> u32 {
    T::count(v)
}

pub fn run() -> String {
    let v = [One, One];
    format!("{} {}", any::<*mut List, One>(&v), any::<*mut Array, One>(&v))
}
