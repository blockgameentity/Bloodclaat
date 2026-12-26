//! A function that only hands back what it is given, there for its bound, as futures' `assert_stream`.
//! The `impl` for a kept closure is a named gap, and the function that checks for it stands.
//@ gap: closure type parameter
use std::fmt::Debug;

pub trait Steps {
    type Item;
    fn step(&mut self) -> Option<Self::Item>;
}

pub struct Count {
    left: u32,
}

impl Steps for Count {
    type Item = u32;
    fn step(&mut self) -> Option<u32> {
        self.left = self.left.checked_sub(1)?;
        Some(self.left)
    }
}

pub struct Ask<F> {
    ask: F,
    asked: u32,
}

impl<T, F: FnMut(u32) -> Option<T>> Steps for Ask<F> {
    type Item = T;
    fn step(&mut self) -> Option<T> {
        self.asked += 1;
        (self.ask)(self.asked)
    }
}

pub(crate) fn assert_steps<T, S>(steps: S) -> S
where
    S: Steps<Item = T>,
{
    steps
}

fn shown<T: Debug>(value: T) -> T {
    println!("{value:?}");
    value
}

pub fn count(left: u32) -> Count {
    assert_steps::<u32, _>(Count { left })
}

pub fn ask<T, F: FnMut(u32) -> Option<T>>(ask: F) -> Ask<F> {
    assert_steps::<T, _>(Ask { ask, asked: 0 })
}

fn main() {
    let mut steps = count(shown(2));
    while let Some(n) = steps.step() {
        println!("{n}");
    }
}
