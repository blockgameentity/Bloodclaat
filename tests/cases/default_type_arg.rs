//! A struct and an enum whose last type parameter has a default that fields leave out.
use std::marker::PhantomData;

pub struct Tagged<T = u16> {
    raw: u32,
    tag: PhantomData<T>,
}

pub enum Slot<T = u8> {
    Full(T),
    Empty,
}

pub struct Holder {
    a: Tagged,
    b: Tagged<u8>,
    c: Slot,
    d: Slot<u32>,
}

fn show(s: &Slot) -> u32 {
    match s {
        Slot::Full(x) => u32::from(*x),
        Slot::Empty => 0,
    }
}

pub fn run() -> String {
    let h = Holder {
        a: Tagged { raw: 1, tag: PhantomData },
        b: Tagged { raw: 2, tag: PhantomData },
        c: Slot::Full(3),
        d: Slot::Empty,
    };
    let d = match h.d {
        Slot::Full(x) => x,
        Slot::Empty => 9,
    };
    format!("{} {} {} {d}\n", h.a.raw, h.b.raw, show(&h.c))
}
