//! A trait of the program for `[u8]` whose method answers a struct that views what `self` lends.
pub struct Units<'a> {
    left: &'a [u8],
}

impl<'a> Units<'a> {
    fn new(left: &'a [u8]) -> Self {
        Units { left }
    }
}

impl Iterator for Units<'_> {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        let (first, rest) = self.left.split_first()?;
        self.left = rest;
        Some(*first)
    }
}

pub trait UnitsExt {
    fn units(&self) -> Units<'_>;
    fn twice(&self) -> usize;
}

impl UnitsExt for [u8] {
    fn units(&self) -> Units<'_> {
        Units::new(self)
    }
    fn twice(&self) -> usize {
        self.len() * 2
    }
}

fn sum(list: &[u8]) -> u32 {
    let units = list.units();
    units.map(u32::from).sum()
}

pub fn run() -> String {
    let list = vec![1u8, 2, 250];
    let upper: String = b"abc"[..]
        .units()
        .map(|c| char::from(c).to_ascii_uppercase())
        .collect();
    format!("{upper} {} {}", sum(&list), list[1..].twice())
}
