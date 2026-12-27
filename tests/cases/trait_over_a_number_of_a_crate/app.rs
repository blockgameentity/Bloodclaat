// A constant of a trait that takes a number, where trait, impl and reader are three crates, as icu_locale_core's subtags.
use niche::Niche;
use tiny::Tiny;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key(Tiny<2>);
impl Niche<2> for Key { const PATTERN: [u8; 2] = <Tiny<2>>::PATTERN; }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Script(Tiny<4>);
impl Niche<4> for Script { const PATTERN: [u8; 4] = <Tiny<4>>::PATTERN; }

pub fn run() -> String { format!("{:?} {:?} {:?} {:?}", Key::PATTERN, Script::PATTERN, Key(Tiny([1, 2])), Script(Tiny([3; 4])).0 .0) }
