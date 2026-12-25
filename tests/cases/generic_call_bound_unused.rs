// A generic method that calls nothing on its type parameter, given one of two types that are one
// in Blood, as serde's `visit_none` for an `Option<char>`: nothing of the other block can run.

use std::marker::PhantomData;

trait Named {
    fn named() -> u32;
}

impl Named for u32 {
    fn named() -> u32 {
        1
    }
}

impl Named for char {
    fn named() -> u32 {
        2
    }
}

struct Seen<T>(PhantomData<T>);

trait Visit {
    type Value;
    fn none<E: Default>(self) -> Result<Self::Value, E>;
}

impl<T: Named> Visit for Seen<T> {
    type Value = Option<T>;
    fn none<E: Default>(self) -> Result<Option<T>, E> {
        Ok(None)
    }
}

fn read<V: Visit>(visitor: V) -> Result<V::Value, u8> {
    visitor.none()
}

pub fn run() -> String {
    let got: Result<Option<char>, u8> = read(Seen::<char>(PhantomData));
    format!("{got:?}")
}
