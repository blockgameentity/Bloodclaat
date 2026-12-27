//! `mem::replace` of what holds a part of a type parameter, as the `MaybeDone<Fut>` of futures-util, in a program that gives it a part that is lent.
use std::marker::PhantomData;
use std::mem;

pub trait Steps {
    type Item;
    fn step(&mut self) -> Option<Self::Item>;
}

#[derive(Debug)]
pub struct Name(String);

/// As the `Empty` of futures-util: what it would give is lent or not.
pub struct Empty<T>(PhantomData<T>);

impl<T> Steps for Empty<T> {
    type Item = T;
    fn step(&mut self) -> Option<T> {
        None
    }
}

pub struct Count(u32);

impl Steps for Count {
    type Item = Vec<u32>;
    fn step(&mut self) -> Option<Vec<u32>> {
        self.0 = self.0.checked_sub(1)?;
        Some(vec![self.0; 2])
    }
}

pub enum Maybe<S: Steps> {
    Going(S),
    Done(S::Item),
    Gone,
}

impl<S: Steps> Maybe<S> {
    fn take_output(&mut self) -> Option<S::Item> {
        match self {
            Maybe::Done(_) => {}
            Maybe::Going(_) | Maybe::Gone => return None,
        }
        match mem::replace(self, Maybe::Gone) {
            Maybe::Done(x) => Some(x),
            _ => unreachable!(),
        }
    }
}

fn main() {
    let list: Vec<Name> = ["one", "two", "three"].iter().map(|s| Name(s.to_string())).collect();
    let mut lent: Maybe<Empty<&Name>> = Maybe::Done(&list[1]);
    println!("{:?} {:?}", lent.take_output(), lent.take_output());
    let mut going = Maybe::Going(Count(1));
    let mut own: Maybe<Count> = Maybe::Done(vec![7]);
    println!("{:?} {:?} {:?}", own.take_output(), own.take_output(), going.take_output());
}
