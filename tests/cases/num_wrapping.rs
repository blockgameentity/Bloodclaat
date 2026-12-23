//! `std::num::Wrapping`: arithmetic that wraps, and a trait of the crate's own on it.
use std::num::Wrapping;

trait Halve {
    fn halve(self) -> Self;
}

impl Halve for Wrapping<u32> {
    fn halve(self) -> Wrapping<u32> {
        Wrapping(self.0 / 2)
    }
}

struct Counter {
    at: Wrapping<u8>,
}

fn add<const N: usize>(all: [Wrapping<i32>; N]) -> Wrapping<i32> {
    let mut sum = Wrapping(0);
    for one in all {
        sum += one;
    }
    sum
}

pub fn run() -> String {
    let made: Vec<Wrapping<u16>> = [1u16, 2].into_iter().map(Wrapping).collect();
    let build: fn(u8) -> Wrapping<u8> = Wrapping;
    let a = Wrapping(u32::MAX) + Wrapping(3);
    let b = Wrapping(5u32) - Wrapping(9);
    let c = Wrapping(70000u32) * Wrapping(70000);
    let d = Wrapping(i8::MIN) / Wrapping(-1);
    let e = -Wrapping(i16::MIN);
    let f = !Wrapping(12u64);
    let g = (Wrapping(1u32) << 33) >> 1usize;
    let h = (Wrapping(12u32) & Wrapping(10)) | (Wrapping(1u32) ^ Wrapping(3));
    let mut counter = Counter { at: Wrapping(250) };
    counter.at += Wrapping(10);
    counter.at *= Wrapping(100);
    let same = a == Wrapping(2);
    let less = b < a;
    format!(
        "{} {} {} {} {} {} {} {} {} {same} {less} {} {} {}\n",
        a.0, b.0, c.0, d.0, e.0, f.0, g.0, h.0, counter.at.0,
        a.halve().0,
        add([Wrapping(i32::MAX), Wrapping(5)]).0,
        made[1].0 + build(3).0 as u16,
    )
}
