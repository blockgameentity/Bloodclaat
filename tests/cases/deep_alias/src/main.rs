//! An alias nested deeper than the translator reads JSON, as typenum's large numbers: the crate
//! translates, and a use the dump has expanded needs nothing of the alias.

#![allow(dead_code)]

pub struct W<T>(pub T);

pub type Deep = W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<W<u8>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>;
pub type Twice = Deep;

fn peel(d: Deep) -> u8 {
    d.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0
}

fn main() {
    let n: Deep = W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(W(7u8))))))))))))))))))))))))))))))))))))))));
    println!("{}", peel(n));
}
