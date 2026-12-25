//! A private `const fn` that only the methods of a blanket impl over a type parameter call, in a
//! dependency whose user calls none of them; and one of a blanket that the user calls.
use std::ops::{Add, Sub};

pub trait Nanos {
    fn nanos(&self) -> u32;
}

pub trait Round {
    fn rounded(self, digits: u16) -> Self;
    fn cut(self, digits: u16) -> Self;
}

impl<T> Round for T
where
    T: Nanos + Add<u32, Output = T> + Sub<u32, Output = T>,
{
    fn rounded(self, digits: u16) -> T {
        let span = span_for_digits(digits);
        let down = self.nanos() % span;
        if down > span / 2 { self + (span - down) } else { self - down }
    }

    fn cut(self, digits: u16) -> T {
        let down = self.nanos() % span_for_digits(digits);
        self - down
    }
}

const fn span_for_digits(digits: u16) -> u32 {
    match digits {
        0 => 1000,
        1 => 100,
        _ => 1,
    }
}

#[derive(Clone, Copy)]
pub struct Time(pub u32);

impl Nanos for Time {
    fn nanos(&self) -> u32 {
        self.0
    }
}

impl Add<u32> for Time {
    type Output = Time;
    fn add(self, more: u32) -> Time {
        Time(self.0 + more)
    }
}

impl Sub<u32> for Time {
    type Output = Time;
    fn sub(self, less: u32) -> Time {
        Time(self.0 - less)
    }
}

/// One that is called, so it is written, and what it calls with it.
pub trait Halve {
    fn halved(&self) -> u32;
}

impl<T: Nanos> Halve for T {
    fn halved(&self) -> u32 {
        self.nanos() / half_of()
    }
}

const fn half_of() -> u32 {
    2
}
