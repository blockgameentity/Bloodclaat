// A constant of a trait with a number for parameter, as zerovec's NicheBytes: of a type with the same number, of one with another trait's number, and of a plain type.
pub trait Niche<const N: usize> { const PATTERN: [u8; N]; }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tiny<const N: usize>([u8; N]);
impl<const N: usize> Niche<N> for Tiny<N> { const PATTERN: [u8; N] = [255; N]; }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key(Tiny<2>);
impl Niche<2> for Key { const PATTERN: [u8; 2] = <Tiny<2>>::PATTERN; }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Script(Tiny<4>);
impl Niche<4> for Script { const PATTERN: [u8; 4] = <Tiny<4>>::PATTERN; }
impl Niche<1> for bool { const PATTERN: [u8; 1] = [2]; }

pub fn run() -> String {
    format!("{:?} {:?} {:?} {:?}", Key::PATTERN, Script::PATTERN, <bool as Niche<1>>::PATTERN, Tiny::<3>::PATTERN)
}
