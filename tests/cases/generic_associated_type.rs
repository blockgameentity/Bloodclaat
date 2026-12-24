//! `type Arr<T> = [T; 4]` behind a struct of a size: the element type of the value is not written
//! down, so what needs it is a gap and no `T` that nothing binds is written.
//@ gap: generic associated type

pub trait Size {
    type Arr<T>;
    fn len() -> usize;
}

pub struct Four;

impl Size for Four {
    type Arr<T> = [T; 4];
    fn len() -> usize {
        4
    }
}

pub struct Held<S: Size>(pub S::Arr<u8>);

pub trait Fill {
    fn first(held: &Held<Four>) -> u8;
}

pub struct Plain;

impl Fill for Plain {
    fn first(held: &Held<Four>) -> u8 {
        held.0[0]
    }
}

pub fn run() -> String {
    "4".to_string()
}
